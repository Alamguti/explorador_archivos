use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;

use crate::i18n::I18n;

pub fn validate_entry_name<'a>(raw: &'a str, i18n: &I18n) -> Result<&'a str, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed == "."
        || trimmed == ".."
        || trimmed.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
    {
        return Err(i18n.invalid_name().to_string());
    }
    Ok(trimmed)
}

pub fn unique_path(dest_dir: &Path, desired_name: &str) -> PathBuf {
    let candidate = dest_dir.join(desired_name);
    if !candidate.exists() {
        return candidate;
    }

    let path = Path::new(desired_name);
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(desired_name);
    let ext = path.extension().and_then(|e| e.to_str());

    for n in 1..10_000 {
        let next_name = match ext {
            Some(e) if !e.is_empty() => format!("{} ({}).{}", stem, n, e),
            _ => format!("{} ({})", stem, n),
        };
        let next = dest_dir.join(next_name);
        if !next.exists() {
            return next;
        }
    }
    dest_dir.join(desired_name)
}

pub fn create_folder(parent: &Path, raw_name: &str, i18n: &I18n) -> Result<PathBuf, String> {
    let name = validate_entry_name(raw_name, i18n)?;
    let target = parent.join(name);
    fs::create_dir(&target).map_err(|e| i18n.op_error(&e.to_string()))?;
    Ok(target)
}

pub fn rename_item(path: &Path, raw_new_name: &str, i18n: &I18n) -> Result<PathBuf, String> {
    let name = validate_entry_name(raw_new_name, i18n)?;
    let parent = path
        .parent()
        .ok_or_else(|| i18n.op_error("missing parent directory"))?;
    let target = parent.join(name);
    if target == path {
        return Ok(target);
    }
    fs::rename(path, &target).map_err(|e| i18n.op_error(&e.to_string()))?;
    Ok(target)
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let target = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_recursive(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

fn remove_path(path: &Path) -> io::Result<()> {
    if path.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}

pub fn copy_or_move_items(
    sources: &[PathBuf],
    dest_dir: &Path,
    is_cut: bool,
    i18n: &I18n,
) -> Result<usize, String> {
    let mut processed = 0;

    for src in sources {
        if !src.exists() {
            continue;
        }
        if src.is_dir() && dest_dir.starts_with(src) {
            return Err(i18n.op_error("cannot copy or move a folder into itself"));
        }
        let Some(name) = src.file_name().and_then(|n| n.to_str()) else {
            continue;
        };

        if is_cut {
            if src.parent() == Some(dest_dir) {
                continue;
            }
            let target = unique_path(dest_dir, name);
            if fs::rename(src, &target).is_err() {
                if src.is_dir() {
                    copy_dir_recursive(src, &target).map_err(|e| i18n.op_error(&e.to_string()))?;
                } else {
                    fs::copy(src, &target).map_err(|e| i18n.op_error(&e.to_string()))?;
                }
                remove_path(src).map_err(|e| i18n.op_error(&e.to_string()))?;
            }
        } else {
            let target = unique_path(dest_dir, name);
            if src.is_dir() {
                copy_dir_recursive(src, &target).map_err(|e| i18n.op_error(&e.to_string()))?;
            } else {
                fs::copy(src, &target).map_err(|e| i18n.op_error(&e.to_string()))?;
            }
        }
        processed += 1;
    }

    Ok(processed)
}

pub fn create_zip_from_items(
    items: &[PathBuf],
    dest_dir: &Path,
    i18n: &I18n,
) -> Result<PathBuf, String> {
    if items.is_empty() {
        return Err(i18n.op_error("no items selected"));
    }

    let base_name = if items.len() == 1 {
        let single = &items[0];
        let stem = if single.is_dir() {
            single.file_name().and_then(|n| n.to_str())
        } else {
            single.file_stem().and_then(|n| n.to_str())
        }
        .unwrap_or("archive");
        format!("{}.zip", stem)
    } else {
        "archive.zip".to_string()
    };

    let zip_path = unique_path(dest_dir, &base_name);
    let file = File::create(&zip_path).map_err(|e| i18n.op_error(&e.to_string()))?;
    let mut writer = zip::ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    for item in items {
        let Some(item_name) = item.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if item.is_dir() {
            let root_parent = item.parent().unwrap_or(item);
            for entry in WalkDir::new(item).into_iter().filter_map(|e| e.ok()) {
                let p = entry.path();
                let rel = p
                    .strip_prefix(root_parent)
                    .unwrap_or(p)
                    .to_string_lossy()
                    .replace('\\', "/");
                if rel.is_empty() {
                    continue;
                }
                if entry.file_type().is_dir() {
                    let dir_name = if rel.ends_with('/') {
                        rel
                    } else {
                        format!("{}/", rel)
                    };
                    writer
                        .add_directory(dir_name, options)
                        .map_err(|e| i18n.op_error(&e.to_string()))?;
                } else if entry.file_type().is_file() {
                    writer
                        .start_file(rel, options)
                        .map_err(|e| i18n.op_error(&e.to_string()))?;
                    let mut f = File::open(p).map_err(|e| i18n.op_error(&e.to_string()))?;
                    io::copy(&mut f, &mut writer).map_err(|e| i18n.op_error(&e.to_string()))?;
                }
            }
        } else if item.is_file() {
            writer
                .start_file(item_name, options)
                .map_err(|e| i18n.op_error(&e.to_string()))?;
            let mut f = File::open(item).map_err(|e| i18n.op_error(&e.to_string()))?;
            io::copy(&mut f, &mut writer).map_err(|e| i18n.op_error(&e.to_string()))?;
        }
    }

    writer.finish().map_err(|e| i18n.op_error(&e.to_string()))?;
    Ok(zip_path)
}

pub fn extract_zip_all(
    zip_path: &Path,
    dest_parent: &Path,
    i18n: &I18n,
) -> Result<PathBuf, String> {
    let stem = zip_path
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("extracted");
    let target_root = unique_path(dest_parent, stem);
    fs::create_dir_all(&target_root).map_err(|e| i18n.op_error(&e.to_string()))?;

    let file = File::open(zip_path).map_err(|e| i18n.archive_read_error(&e.to_string()))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| i18n.archive_read_error(&e.to_string()))?;

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| i18n.archive_entry_error(&e.to_string()))?;
        let Some(rel_path) = entry.enclosed_name() else {
            continue;
        };
        let out_path = target_root.join(rel_path);
        if entry.is_dir() {
            fs::create_dir_all(&out_path).map_err(|e| i18n.op_error(&e.to_string()))?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent).map_err(|e| i18n.op_error(&e.to_string()))?;
            }
            let mut out_file =
                File::create(&out_path).map_err(|e| i18n.op_error(&e.to_string()))?;
            io::copy(&mut entry, &mut out_file).map_err(|e| i18n.op_error(&e.to_string()))?;
        }
    }

    Ok(target_root)
}

pub fn extract_zip_entry(
    zip_path: &Path,
    entry_index: usize,
    dest_dir: &Path,
    i18n: &I18n,
) -> Result<PathBuf, String> {
    let file = File::open(zip_path).map_err(|e| i18n.archive_read_error(&e.to_string()))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| i18n.archive_read_error(&e.to_string()))?;
    let mut entry = archive
        .by_index(entry_index)
        .map_err(|e| i18n.archive_entry_error(&e.to_string()))?;

    if entry.is_dir() {
        return Err(i18n.op_error("cannot extract directory as single file"));
    }

    let safe_name = entry
        .enclosed_name()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
        .unwrap_or_else(|| "extracted_file".to_string());

    let out_path = unique_path(dest_dir, &safe_name);
    let mut out_file = File::create(&out_path).map_err(|e| i18n.op_error(&e.to_string()))?;
    io::copy(&mut entry, &mut out_file).map_err(|e| i18n.op_error(&e.to_string()))?;
    Ok(out_path)
}

pub fn extract_zip_entry_to_temp(
    zip_path: &Path,
    entry_index: usize,
    i18n: &I18n,
) -> Result<PathBuf, String> {
    let temp_dir = std::env::temp_dir().join("explorador_zip_preview");
    fs::create_dir_all(&temp_dir).map_err(|e| i18n.op_error(&e.to_string()))?;
    extract_zip_entry(zip_path, entry_index, &temp_dir, i18n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Language;
    use tempfile::tempdir;

    #[test]
    fn test_create_folder_and_rename() {
        let dir = tempdir().unwrap();
        let i18n = I18n::new(Language::Spanish);

        let created = create_folder(dir.path(), "proyectos", &i18n).unwrap();
        assert!(created.is_dir());

        let renamed = rename_item(&created, "archivo_final", &i18n).unwrap();
        assert!(!created.exists());
        assert!(renamed.is_dir());
        assert_eq!(renamed.file_name().unwrap(), "archivo_final");

        assert!(create_folder(dir.path(), "bad/name", &i18n).is_err());
        assert!(create_folder(dir.path(), "   ", &i18n).is_err());
    }

    #[test]
    fn test_copy_and_move_with_collision() {
        let dir = tempdir().unwrap();
        let src_dir = dir.path().join("src");
        let dst_dir = dir.path().join("dst");
        fs::create_dir_all(src_dir.join("nested")).unwrap();
        fs::create_dir_all(&dst_dir).unwrap();
        let file = src_dir.join("note.txt");
        fs::write(&file, b"hello").unwrap();
        fs::write(src_dir.join("nested").join("sub.txt"), b"sub").unwrap();

        let i18n = I18n::new(Language::English);
        // Copy file into same folder -> creates "note (1).txt"
        copy_or_move_items(std::slice::from_ref(&file), &src_dir, false, &i18n).unwrap();
        assert!(src_dir.join("note (1).txt").exists());

        // Copy folder recursively
        let nested = src_dir.join("nested");
        copy_or_move_items(std::slice::from_ref(&nested), &dst_dir, false, &i18n).unwrap();
        assert!(dst_dir.join("nested").join("sub.txt").exists());
        assert!(nested.exists());

        // Move file to dst
        copy_or_move_items(std::slice::from_ref(&file), &dst_dir, true, &i18n).unwrap();
        assert!(!file.exists());
        assert_eq!(fs::read(dst_dir.join("note.txt")).unwrap(), b"hello");

        // Prevent copying folder into itself
        assert!(copy_or_move_items(
            std::slice::from_ref(&src_dir),
            &src_dir.join("nested"),
            false,
            &i18n
        )
        .is_err());
    }

    #[test]
    fn test_compress_and_extract_zip() {
        let dir = tempdir().unwrap();
        let i18n = I18n::new(Language::English);
        let folder = dir.path().join("bundle");
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("a.txt"), b"alpha").unwrap();
        let extra = dir.path().join("b.txt");
        fs::write(&extra, b"beta").unwrap();

        let zip_path = create_zip_from_items(&[folder, extra], dir.path(), &i18n).unwrap();
        assert!(zip_path.is_file());

        let out_dir = dir.path().join("out");
        fs::create_dir(&out_dir).unwrap();
        let extracted_root = extract_zip_all(&zip_path, &out_dir, &i18n).unwrap();
        assert_eq!(
            fs::read(extracted_root.join("bundle").join("a.txt")).unwrap(),
            b"alpha"
        );
        assert_eq!(fs::read(extracted_root.join("b.txt")).unwrap(), b"beta");

        let single_out = extract_zip_entry(&zip_path, 1, &out_dir, &i18n).unwrap();
        assert!(single_out.is_file());
    }
}
