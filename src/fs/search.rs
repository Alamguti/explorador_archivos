use rayon::prelude::*;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use walkdir::WalkDir;

use super::{classify_kind, is_hidden_entry, FileItem};
use crate::i18n::I18n;

pub fn search_recursive(
    root: PathBuf,
    query: String,
    tx: Sender<FileItem>,
    cancel: Arc<AtomicBool>,
    i18n: I18n,
) {
    let tokens: Vec<String> = query
        .trim()
        .to_lowercase()
        .split_whitespace()
        .map(String::from)
        .collect();
    if tokens.is_empty() {
        return;
    }

    WalkDir::new(&root)
        .follow_links(false)
        .into_iter()
        .par_bridge()
        .for_each(|entry| {
            if cancel.load(Ordering::Relaxed) {
                return;
            }
            let Ok(entry) = entry else {
                return;
            };
            let path = entry.path();
            if path == root {
                return;
            }

            let is_dir = entry.file_type().is_dir();
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            let extension = if is_dir {
                String::new()
            } else {
                path.extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_lowercase()
            };
            let metadata = entry.metadata().ok();
            let size = if is_dir {
                0
            } else {
                metadata.as_ref().map(|m| m.len()).unwrap_or(0)
            };
            let modified = metadata.as_ref().and_then(|m| m.modified().ok());
            let is_hidden = is_hidden_entry(&name, metadata.as_ref());
            let kind_label = classify_kind(is_dir, &extension, &i18n);

            let mut matches = true;
            for token in &tokens {
                if token.starts_with('>') {
                    if let Some(min_bytes) = parse_min_size(token) {
                        if size < min_bytes {
                            matches = false;
                            break;
                        }
                        continue;
                    }
                }
                if let Some(ext_q) = token
                    .strip_prefix("ext:")
                    .or_else(|| token.strip_prefix('.'))
                {
                    if !ext_q.is_empty() {
                        if is_dir || !extension.contains(ext_q) {
                            matches = false;
                            break;
                        }
                        continue;
                    }
                }
                if !name.to_lowercase().contains(token)
                    && !kind_label.to_lowercase().contains(token)
                {
                    matches = false;
                    break;
                }
            }

            if matches {
                let relative = path
                    .parent()
                    .and_then(|p| p.strip_prefix(&root).ok())
                    .map(|r| r.to_string_lossy().to_string())
                    .unwrap_or_default();
                let item = FileItem {
                    name,
                    path: path.to_path_buf(),
                    relative_path: relative,
                    is_dir,
                    is_hidden,
                    extension,
                    kind_label,
                    size_bytes: size,
                    modified,
                };
                if tx.send(item).is_err() {
                    cancel.store(true, Ordering::Relaxed);
                }
            }
        });
}

pub fn parse_min_size(query: &str) -> Option<u64> {
    let clean = query.trim().trim_start_matches('>').trim().to_lowercase();
    let (num_str, mult) = if let Some(n) = clean.strip_suffix("gb") {
        (n.trim(), 1024 * 1024 * 1024)
    } else if let Some(n) = clean.strip_suffix("mb") {
        (n.trim(), 1024 * 1024)
    } else if let Some(n) = clean.strip_suffix("kb") {
        (n.trim(), 1024)
    } else {
        (clean.strip_suffix('b')?.trim(), 1)
    };
    num_str
        .parse::<f64>()
        .ok()
        .map(|v| (v * mult as f64) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{I18n, Language};
    use std::fs::File;
    use std::io::Write;
    use std::sync::mpsc;
    use tempfile::tempdir;

    #[test]
    fn test_search_recursive() {
        let dir = tempdir().unwrap();
        let root = dir.path();
        let sub = root.join("videos");
        std::fs::create_dir(&sub).unwrap();
        {
            let mut f1 = File::create(sub.join("clip.mp4")).unwrap();
            f1.write_all(&vec![0u8; 2048]).unwrap();
            let mut f2 = File::create(root.join("notes.txt")).unwrap();
            f2.write_all(b"hello").unwrap();
        }
        let (tx, rx) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        search_recursive(
            root.to_path_buf(),
            ".mp4 >1kb".to_string(),
            tx,
            cancel,
            I18n::new(Language::English),
        );
        let results: Vec<FileItem> = rx.iter().collect();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "clip.mp4");
        assert_eq!(results[0].relative_path, "videos");
    }

    #[test]
    fn test_parse_min_size() {
        assert_eq!(parse_min_size(">500b"), Some(500));
        assert_eq!(parse_min_size(">2kb"), Some(2048));
        assert_eq!(
            parse_min_size(">1.5mb"),
            Some((1.5 * 1024.0 * 1024.0) as u64)
        );
        assert_eq!(parse_min_size(">1gb"), Some(1024 * 1024 * 1024));
        assert_eq!(parse_min_size("500"), None);
        assert_eq!(parse_min_size(">abc"), None);
    }

    #[test]
    fn test_search_recursive_respects_cancel_and_ext_prefix() {
        let dir = tempdir().unwrap();
        let root = dir.path();
        std::fs::write(root.join("archive.zip"), b"zip").unwrap();
        std::fs::write(root.join("readme.txt"), b"txt").unwrap();

        let (tx, rx) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        search_recursive(
            root.to_path_buf(),
            "ext:zip arch".to_string(),
            tx,
            cancel,
            I18n::new(Language::Spanish),
        );
        let results: Vec<FileItem> = rx.iter().collect();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "archive.zip");

        let (tx2, rx2) = mpsc::channel();
        let cancel2 = Arc::new(AtomicBool::new(true));
        search_recursive(
            root.to_path_buf(),
            "archive".to_string(),
            tx2,
            cancel2,
            I18n::new(Language::Spanish),
        );
        assert_eq!(rx2.iter().count(), 0);
    }
}
