use eframe::egui;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::thread;

use super::{is_image_extension, is_zip_extension, FileItem};
use crate::i18n::I18n;

const TEXT_PREVIEW_BYTES: u64 = 65536;
const MAX_ARCHIVE_ENTRIES: usize = 5000;
const MAX_ARCHIVE_IMAGE_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct ArchiveEntryInfo {
    pub name: String,
    pub is_dir: bool,
    pub size_bytes: u64,
    pub compressed_bytes: u64,
}

pub enum ArchiveEntryContent {
    Text {
        content: String,
        truncated: bool,
    },
    Image {
        size_bytes: u64,
        width: u32,
        height: u32,
        color_image: egui::ColorImage,
    },
    Binary {
        size_bytes: u64,
        hex_header: String,
    },
    Error(String),
}

pub enum PreviewResult {
    Text {
        name: String,
        content: String,
        truncated: bool,
    },
    ImageRaw {
        name: String,
        size_bytes: u64,
        width: u32,
        height: u32,
        color_image: egui::ColorImage,
    },
    Binary {
        name: String,
        size_bytes: u64,
        hex_header: String,
    },
    Archive {
        path: PathBuf,
        name: String,
        size_bytes: u64,
        entries: Vec<ArchiveEntryInfo>,
        truncated: bool,
    },
    ArchiveEntry {
        archive_path: PathBuf,
        entry_index: usize,
        entry_name: String,
        content: ArchiveEntryContent,
    },
    Error(String),
}

pub fn load_preview_async(item: &FileItem, tx: Sender<PreviewResult>, i18n: I18n) {
    let path: PathBuf = item.path.clone();
    let name = item.name.clone();
    let extension = item.extension.clone();
    let size_bytes = item.size_bytes;

    thread::spawn(move || {
        if is_zip_extension(&extension) {
            let result = match read_archive_entries(&path) {
                Ok((entries, truncated)) => PreviewResult::Archive {
                    path,
                    name,
                    size_bytes,
                    entries,
                    truncated,
                },
                Err(err) => PreviewResult::Error(i18n.archive_read_error(&err)),
            };
            let _ = tx.send(result);
            return;
        }

        if is_image_extension(&extension) {
            let result = match image::open(&path) {
                Ok(img) => {
                    let width = img.width();
                    let height = img.height();
                    let scaled = if width > 1200 || height > 1200 {
                        img.thumbnail(1200, 1200)
                    } else {
                        img
                    };
                    let rgba = scaled.to_rgba8();
                    let size = [rgba.width() as usize, rgba.height() as usize];
                    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                    PreviewResult::ImageRaw {
                        name,
                        size_bytes,
                        width,
                        height,
                        color_image,
                    }
                }
                Err(e) => PreviewResult::Error(i18n.image_decode_error(&e.to_string())),
            };
            let _ = tx.send(result);
            return;
        }

        let result = match std::fs::File::open(&path) {
            Ok(mut file) => {
                let mut buffer = Vec::with_capacity(TEXT_PREVIEW_BYTES as usize);
                match (&mut file)
                    .take(TEXT_PREVIEW_BYTES)
                    .read_to_end(&mut buffer)
                {
                    Ok(read_bytes) => {
                        let sample = &buffer[..read_bytes.min(512)];
                        if sample.contains(&0) {
                            let hex: String = sample
                                .iter()
                                .take(256)
                                .map(|b| format!("{:02X} ", b))
                                .collect();
                            PreviewResult::Binary {
                                name,
                                size_bytes,
                                hex_header: hex,
                            }
                        } else {
                            let content = String::from_utf8_lossy(&buffer).to_string();
                            PreviewResult::Text {
                                name,
                                content,
                                truncated: read_bytes as u64 == TEXT_PREVIEW_BYTES,
                            }
                        }
                    }
                    Err(e) => PreviewResult::Error(e.to_string()),
                }
            }
            Err(e) => PreviewResult::Error(e.to_string()),
        };
        let _ = tx.send(result);
    });
}

pub fn load_archive_entry_async(
    archive_path: PathBuf,
    entry_index: usize,
    entry_name: String,
    tx: Sender<PreviewResult>,
    i18n: I18n,
) {
    thread::spawn(move || {
        let content = read_archive_entry(&archive_path, entry_index, &i18n);
        let _ = tx.send(PreviewResult::ArchiveEntry {
            archive_path,
            entry_index,
            entry_name,
            content,
        });
    });
}

fn display_zip_name(
    decoded: Result<std::borrow::Cow<'_, str>, zip::result::ZipError>,
    raw: &[u8],
) -> String {
    match decoded {
        Ok(name) => name.into_owned(),
        Err(_) => String::from_utf8_lossy(raw).into_owned(),
    }
}

fn read_archive_entries(path: &Path) -> Result<(Vec<ArchiveEntryInfo>, bool), String> {
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    let total = archive.len();
    let limit = total.min(MAX_ARCHIVE_ENTRIES);
    let mut entries = Vec::with_capacity(limit);

    for index in 0..limit {
        let entry = archive.by_index_data(index).map_err(|e| e.to_string())?;
        entries.push(ArchiveEntryInfo {
            name: display_zip_name(entry.name(), entry.name_raw()),
            is_dir: entry.is_dir(),
            size_bytes: entry.size(),
            compressed_bytes: entry.compressed_size(),
        });
    }

    Ok((entries, total > limit))
}

fn read_archive_entry(path: &Path, index: usize, i18n: &I18n) -> ArchiveEntryContent {
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(err) => return ArchiveEntryContent::Error(i18n.archive_read_error(&err.to_string())),
    };
    let mut archive = match zip::ZipArchive::new(file) {
        Ok(archive) => archive,
        Err(err) => return ArchiveEntryContent::Error(i18n.archive_read_error(&err.to_string())),
    };
    let mut entry = match archive.by_index(index) {
        Ok(entry) => entry,
        Err(err) => return ArchiveEntryContent::Error(i18n.archive_entry_error(&err.to_string())),
    };

    let name = display_zip_name(entry.name(), entry.name_raw());
    let extension = Path::new(&name)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_lowercase();
    let size_bytes = entry.size();

    if is_image_extension(&extension) {
        if size_bytes > MAX_ARCHIVE_IMAGE_BYTES {
            return ArchiveEntryContent::Error(
                i18n.archive_image_too_large(&super::format_size(size_bytes)),
            );
        }
        let mut bytes = Vec::with_capacity(size_bytes as usize);
        if let Err(err) = entry.read_to_end(&mut bytes) {
            return ArchiveEntryContent::Error(i18n.archive_entry_error(&err.to_string()));
        }
        return match image::load_from_memory(&bytes) {
            Ok(img) => {
                let width = img.width();
                let height = img.height();
                let scaled = if width > 1200 || height > 1200 {
                    img.thumbnail(1200, 1200)
                } else {
                    img
                };
                let rgba = scaled.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                ArchiveEntryContent::Image {
                    size_bytes,
                    width,
                    height,
                    color_image: egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()),
                }
            }
            Err(err) => ArchiveEntryContent::Error(i18n.image_decode_error(&err.to_string())),
        };
    }

    let mut buffer = Vec::with_capacity(size_bytes.min(TEXT_PREVIEW_BYTES) as usize);
    match (&mut entry)
        .take(TEXT_PREVIEW_BYTES)
        .read_to_end(&mut buffer)
    {
        Ok(read_bytes) => {
            let sample = &buffer[..read_bytes.min(512)];
            if sample.contains(&0) {
                let hex: String = sample
                    .iter()
                    .take(256)
                    .map(|b| format!("{:02X} ", b))
                    .collect();
                ArchiveEntryContent::Binary {
                    size_bytes,
                    hex_header: hex,
                }
            } else {
                ArchiveEntryContent::Text {
                    content: String::from_utf8_lossy(&buffer).to_string(),
                    truncated: read_bytes as u64 == TEXT_PREVIEW_BYTES,
                }
            }
        }
        Err(err) => ArchiveEntryContent::Error(i18n.archive_entry_error(&err.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Language;
    use std::io::Write;
    use tempfile::tempdir;

    fn make_zip(path: &Path) {
        let file = std::fs::File::create(path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default();
        zip.add_directory("docs/", options).unwrap();
        zip.start_file("hello.txt", options).unwrap();
        zip.write_all(b"hello zip").unwrap();
        zip.start_file("docs/readme.md", options).unwrap();
        zip.write_all(b"# title").unwrap();
        zip.start_file("bin.dat", options).unwrap();
        zip.write_all(&[0x7F, 0x45, 0x4C, 0x46, 0x00, 0x01])
            .unwrap();
        zip.finish().unwrap();
    }

    #[test]
    fn lists_archive_entries() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("sample.zip");
        make_zip(&path);

        let (entries, truncated) = read_archive_entries(&path).unwrap();
        assert!(!truncated);
        assert_eq!(entries.len(), 4);
        assert!(entries.iter().any(|e| e.name == "docs/" && e.is_dir));
        assert!(entries
            .iter()
            .any(|e| e.name == "hello.txt" && !e.is_dir && e.size_bytes == 9));
        assert!(entries
            .iter()
            .any(|e| e.name == "docs/readme.md" && !e.is_dir));
        assert!(entries.iter().any(|e| e.name == "bin.dat" && !e.is_dir));
    }

    #[test]
    fn reads_archive_entry_text() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("sample.zip");
        make_zip(&path);

        let content = read_archive_entry(&path, 1, &I18n::new(Language::English));
        match content {
            ArchiveEntryContent::Text { content, truncated } => {
                assert_eq!(content, "hello zip");
                assert!(!truncated);
            }
            _ => panic!("expected text entry"),
        }
    }

    #[test]
    fn reads_archive_entry_binary() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("sample.zip");
        make_zip(&path);

        let content = read_archive_entry(&path, 3, &I18n::new(Language::Spanish));
        match content {
            ArchiveEntryContent::Binary {
                size_bytes,
                hex_header,
            } => {
                assert_eq!(size_bytes, 6);
                assert!(hex_header.starts_with("7F 45 4C 46 00 01"));
            }
            _ => panic!("expected binary entry"),
        }
    }

    #[test]
    fn reads_archive_entry_image() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("img.zip");

        let mut png_bytes = Vec::new();
        let img = image::RgbaImage::from_pixel(3, 2, image::Rgba([255, 0, 0, 255]));
        image::DynamicImage::ImageRgba8(img)
            .write_to(
                &mut std::io::Cursor::new(&mut png_bytes),
                image::ImageFormat::Png,
            )
            .unwrap();

        {
            let file = std::fs::File::create(&path).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            zip.start_file("pixel.png", zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(&png_bytes).unwrap();
            zip.finish().unwrap();
        }

        let content = read_archive_entry(&path, 0, &I18n::new(Language::English));
        match content {
            ArchiveEntryContent::Image {
                size_bytes,
                width,
                height,
                color_image,
            } => {
                assert_eq!(size_bytes, png_bytes.len() as u64);
                assert_eq!((width, height), (3, 2));
                assert_eq!(color_image.size, [3, 2]);
            }
            _ => panic!("expected image entry"),
        }
    }

    #[test]
    fn truncates_large_archive_text() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("big.zip");
        {
            let file = std::fs::File::create(&path).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            zip.start_file("large.txt", zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(&vec![b'a'; (TEXT_PREVIEW_BYTES + 100) as usize])
                .unwrap();
            zip.finish().unwrap();
        }

        let content = read_archive_entry(&path, 0, &I18n::new(Language::English));
        match content {
            ArchiveEntryContent::Text { content, truncated } => {
                assert!(truncated);
                assert_eq!(content.len(), TEXT_PREVIEW_BYTES as usize);
            }
            _ => panic!("expected truncated text entry"),
        }
    }

    #[test]
    fn handles_invalid_zip_and_missing_entry() {
        let dir = tempdir().unwrap();
        let bad_zip = dir.path().join("broken.zip");
        std::fs::write(&bad_zip, b"not a zip archive").unwrap();
        assert!(read_archive_entries(&bad_zip).is_err());

        let valid_zip = dir.path().join("valid.zip");
        make_zip(&valid_zip);
        let content = read_archive_entry(&valid_zip, 99, &I18n::new(Language::Spanish));
        assert!(matches!(content, ArchiveEntryContent::Error(_)));
    }

    #[test]
    fn loads_zip_preview_async() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("async.zip");
        make_zip(&path);
        let size = std::fs::metadata(&path).unwrap().len();
        let item = FileItem {
            name: "async.zip".to_string(),
            path: path.clone(),
            relative_path: String::new(),
            is_dir: false,
            is_hidden: false,
            extension: "zip".to_string(),
            kind_label: "ZIP".to_string(),
            size_bytes: size,
            modified: None,
        };

        let (tx, rx) = std::sync::mpsc::channel();
        load_preview_async(&item, tx, I18n::new(Language::Spanish));
        let res = rx.recv().unwrap();
        match res {
            PreviewResult::Archive {
                name,
                entries,
                truncated,
                ..
            } => {
                assert_eq!(name, "async.zip");
                assert_eq!(entries.len(), 4);
                assert!(!truncated);
            }
            _ => panic!("expected archive preview result"),
        }
    }
}
