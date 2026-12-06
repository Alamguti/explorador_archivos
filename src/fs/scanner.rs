use rayon::prelude::*;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use super::{classify_kind, is_hidden_entry, ExtensionStat, FileItem, ScanResult};
use crate::i18n::I18n;

pub fn list_directory(path: &Path, i18n: &I18n) -> Result<Vec<FileItem>, String> {
    let entries = fs::read_dir(path).map_err(|e| i18n.read_dir_error(&e.to_string()))?;
    let mut items = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        let metadata = entry.metadata().ok();
        let is_dir = path.is_dir();
        let size = metadata.as_ref().map(|m| m.len()).unwrap_or(0);
        let modified = metadata.as_ref().and_then(|m| m.modified().ok());

        let extension = if is_dir {
            String::new()
        } else {
            path.extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_lowercase()
        };

        let kind_label = classify_kind(is_dir, &extension, i18n);

        if let Some(name) = path.file_name() {
            let name_str = name.to_string_lossy().to_string();
            let is_hidden = is_hidden_entry(&name_str, metadata.as_ref());
            items.push(FileItem {
                name: name_str,
                path,
                relative_path: String::new(),
                is_dir,
                is_hidden,
                extension,
                kind_label,
                size_bytes: size,
                modified,
            });
        }
    }

    items.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    Ok(items)
}

pub fn compute_tree(root: &Path, no_ext_label: &str) -> ScanResult {
    let root_owned = root.to_path_buf();
    type LocalAcc = (
        HashMap<PathBuf, u64>,
        HashMap<PathBuf, HashMap<String, ExtensionStat>>,
    );

    let (mut folder_sizes, extensions_by_folder) = WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .par_bridge()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .fold(
            || (HashMap::new(), HashMap::new()),
            |(mut size_map, mut ext_map): LocalAcc, entry| {
                let bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
                let ext = entry
                    .path()
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or(no_ext_label)
                    .to_lowercase();
                let ext = if ext.is_empty() {
                    no_ext_label.to_string()
                } else {
                    ext
                };

                if let Some(parent) = entry.path().parent() {
                    for ancestor in parent.ancestors() {
                        if !ancestor.starts_with(&root_owned) {
                            break;
                        }
                        let ancestor_buf = ancestor.to_path_buf();
                        *size_map.entry(ancestor_buf.clone()).or_insert(0) += bytes;
                        let ext_entry = ext_map
                            .entry(ancestor_buf)
                            .or_default()
                            .entry(ext.clone())
                            .or_insert_with(|| ExtensionStat {
                                extension: ext.clone(),
                                count: 0,
                                total_bytes: 0,
                            });
                        ext_entry.count += 1;
                        ext_entry.total_bytes += bytes;
                    }
                }
                (size_map, ext_map)
            },
        )
        .reduce(
            || (HashMap::new(), HashMap::new()),
            |(mut a_sizes, mut a_exts), (b_sizes, b_exts)| {
                for (k, v) in b_sizes {
                    *a_sizes.entry(k).or_insert(0) += v;
                }
                for (folder, exts_b) in b_exts {
                    let exts_a = a_exts.entry(folder).or_default();
                    for (k, v) in exts_b {
                        let e = exts_a.entry(k).or_insert_with(|| ExtensionStat {
                            extension: v.extension.clone(),
                            count: 0,
                            total_bytes: 0,
                        });
                        e.count += v.count;
                        e.total_bytes += v.total_bytes;
                    }
                }
                (a_sizes, a_exts)
            },
        );

    folder_sizes.entry(root_owned).or_insert(0);
    ScanResult {
        folder_sizes,
        extensions_by_folder,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{I18n, Language};
    use std::fs::File;
    use std::io::Write;
    use tempfile::tempdir;

    #[test]
    fn test_compute_tree() {
        let dir = tempdir().unwrap();
        let root = dir.path();
        let sub = root.join("videos");
        std::fs::create_dir(&sub).unwrap();
        {
            let mut f1 = File::create(sub.join("clip.mp4")).unwrap();
            f1.write_all(&vec![0u8; 2048]).unwrap();
            let mut f2 = File::create(root.join("notes.txt")).unwrap();
            f2.write_all(b"hello").unwrap();
            let mut f3 = File::create(root.join("README")).unwrap();
            f3.write_all(b"abc").unwrap();
        }
        let scan = compute_tree(root, "(no extension)");
        assert_eq!(scan.folder_sizes.get(&sub), Some(&2048));
        assert_eq!(scan.folder_sizes.get(root), Some(&2056));

        let root_exts = scan.extensions_by_folder.get(root).unwrap();
        assert_eq!(
            root_exts.get("mp4").map(|s| (s.count, s.total_bytes)),
            Some((1, 2048))
        );
        assert_eq!(
            root_exts.get("txt").map(|s| (s.count, s.total_bytes)),
            Some((1, 5))
        );
        assert_eq!(
            root_exts
                .get("(no extension)")
                .map(|s| (s.count, s.total_bytes)),
            Some((1, 3))
        );
        let _ = I18n::new(Language::English); // smoke
    }

    #[test]
    fn test_list_directory_sorts_and_handles_missing() {
        let dir = tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir(root.join("zeta_dir")).unwrap();
        std::fs::create_dir(root.join("alpha_dir")).unwrap();
        std::fs::write(root.join("b_file.ZIP"), b"123").unwrap();
        std::fs::write(root.join("a_file"), b"1").unwrap();

        let i18n = I18n::new(Language::Spanish);
        let items = list_directory(root, &i18n).unwrap();
        let names: Vec<&str> = items.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, vec!["alpha_dir", "zeta_dir", "a_file", "b_file.ZIP"]);
        assert!(items[0].is_dir);
        assert_eq!(items[2].extension, "");
        assert_eq!(items[3].extension, "zip");
        assert_eq!(items[3].size_bytes, 3);

        let err = list_directory(&root.join("does_not_exist"), &i18n).unwrap_err();
        assert!(!err.is_empty());
    }
}
