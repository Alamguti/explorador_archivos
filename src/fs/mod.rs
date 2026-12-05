use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct FileItem {
    pub name: String,
    pub path: PathBuf,
    pub relative_path: String,
    pub is_dir: bool,
    pub extension: String,
    pub kind_label: String,
    pub size_bytes: u64,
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
        "rs" | "py" | "js" | "ts" | "php" | "html" | "css" | "json" => i18n.source_code(&extension.to_uppercase()),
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
}
