use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug)]
pub struct FileItem {
    pub name: String,
    pub path: PathBuf,
    pub relative_path: String,
    pub is_dir: bool,
    pub is_hidden: bool,
    pub extension: String,
    pub kind_label: String,
    pub size_bytes: u64,
    pub modified: Option<SystemTime>,
}

#[derive(Clone, Default, Debug)]
pub struct ExtensionStat {
    pub extension: String,
    pub count: usize,
    pub total_bytes: u64,
}

pub struct ScanResult {
    pub folder_sizes: HashMap<PathBuf, u64>,
    pub extensions_by_folder: HashMap<PathBuf, HashMap<String, ExtensionStat>>,
}

pub mod icons;
pub mod ops;
pub mod preview_loader;
pub mod scanner;
pub mod search;

use crate::i18n::I18n;

pub fn classify_kind(is_dir: bool, extension: &str, i18n: &I18n) -> String {
    if is_dir {
        return i18n.folder_label().to_string();
    }
    match extension {
        "" => i18n.file_label().to_string(),
        "exe" | "msi" | "bat" | "cmd" => i18n.application().to_string(),
        "zip" | "rar" | "7z" | "tar" | "gz" => i18n.compressed(&extension.to_uppercase()),
        "mp4" | "mkv" | "avi" | "mov" | "webm" => i18n.video(&extension.to_uppercase()),
        "mp3" | "wav" | "flac" | "ogg" => i18n.audio(&extension.to_uppercase()),
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" => i18n.image(&extension.to_uppercase()),
        "pdf" => i18n.pdf().to_string(),
        "doc" | "docx" => i18n.word_doc().to_string(),
        "xls" | "xlsx" | "csv" => i18n.spreadsheet().to_string(),
        "txt" | "md" | "log" => i18n.text_doc().to_string(),
        "rs" | "py" | "js" | "ts" | "php" | "html" | "css" | "json" => {
            i18n.source_code(&extension.to_uppercase())
        }
        ext => i18n.file_with_ext(&ext.to_uppercase()),
    }
}

pub fn send_to_trash(path: &std::path::Path, i18n: &I18n) -> Result<(), String> {
    trash::delete(path).map_err(|e| i18n.delete_error(&e.to_string()))
}

pub fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{} KB", bytes / KB)
    } else {
        format!("{} B", bytes)
    }
}

pub fn is_image_extension(ext: &str) -> bool {
    matches!(ext, "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp")
}

pub fn is_zip_extension(ext: &str) -> bool {
    matches!(ext, "zip" | "cbz")
}

pub fn is_hidden_entry(name: &str, metadata: Option<&std::fs::Metadata>) -> bool {
    if name.starts_with('.') {
        return true;
    }
    #[cfg(windows)]
    if let Some(meta) = metadata {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
        return (meta.file_attributes() & FILE_ATTRIBUTE_HIDDEN) != 0;
    }
    #[cfg(target_os = "macos")]
    if let Some(meta) = metadata {
        use std::os::macos::fs::MetadataExt;
        const UF_HIDDEN: u32 = 0x8000;
        return (meta.st_flags() & UF_HIDDEN) != 0;
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = metadata;
    false
}

pub fn format_date(time: Option<SystemTime>) -> String {
    let Some(t) = time else {
        return String::from("—");
    };
    let Ok(dur) = t.duration_since(UNIX_EPOCH) else {
        return String::from("—");
    };
    let secs = dur.as_secs() as i64;
    let offset = chrono::DateTime::<chrono::Local>::from(t)
        .offset()
        .local_minus_utc() as i64;
    format_unix(secs + offset)
}

fn format_unix(secs: i64) -> String {
    let days = secs.div_euclid(86400);
    let day_secs = secs.rem_euclid(86400);
    let hour = day_secs / 3600;
    let min = (day_secs % 3600) / 60;

    // Howard Hinnant's civil-from-days algorithm (UTC)
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };

    format!("{:04}-{:02}-{:02} {:02}:{:02}", y, m, d, hour, min)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Language;

    #[test]
    fn test_format_size() {
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(512), "512 B");
        assert_eq!(format_size(1024), "1 KB");
        assert_eq!(format_size(1536), "1 KB");
        assert_eq!(format_size(1024 * 1024), "1.0 MB");
        assert_eq!(format_size(5 * 1024 * 1024 / 2), "2.5 MB");
        assert_eq!(format_size(1024 * 1024 * 1024), "1.00 GB");
    }

    #[test]
    fn test_extension_helpers() {
        assert!(is_image_extension("png"));
        assert!(is_image_extension("jpg"));
        assert!(!is_image_extension("zip"));

        assert!(is_zip_extension("zip"));
        assert!(is_zip_extension("cbz"));
        assert!(!is_zip_extension("rar"));
    }

    #[test]
    fn test_classify_kind() {
        let es = I18n::new(Language::Spanish);
        let en = I18n::new(Language::English);

        assert_eq!(classify_kind(true, "zip", &es), es.folder_label());
        assert_eq!(classify_kind(false, "", &en), en.file_label());
        assert_eq!(classify_kind(false, "zip", &es), es.compressed("ZIP"));
        assert_eq!(classify_kind(false, "png", &en), en.image("PNG"));
        assert_eq!(classify_kind(false, "rs", &en), en.source_code("RS"));
        assert_eq!(classify_kind(false, "xyz", &en), en.file_with_ext("XYZ"));
    }

    #[test]
    fn test_format_date_and_hidden() {
        assert_eq!(format_date(None), "—");
        assert_eq!(format_unix(0), "1970-01-01 00:00");
        // 2024-02-29 12:34 UTC -> 1709210040
        assert_eq!(format_unix(1709210040), "2024-02-29 12:34");
        // La fecha local siempre tiene el formato esperado (independiente del huso).
        assert_eq!(format_date(Some(UNIX_EPOCH)).len(), 16);

        assert!(is_hidden_entry(".gitignore", None));
        assert!(!is_hidden_entry("notes.txt", None));
    }
}
