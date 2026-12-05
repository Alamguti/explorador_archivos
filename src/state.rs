use eframe::egui;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::thread;
use sysinfo::Disks;

use crate::action::Action;
use crate::fs::preview_loader::{
    load_archive_entry_async, load_preview_async, ArchiveEntryContent, ArchiveEntryInfo, PreviewResult,
};
use crate::fs::scanner as scanner_mod;
use crate::fs::search::{parse_min_size, search_recursive};
use crate::fs::{self, ExtensionStat, FileItem, ScanResult};
use crate::i18n::{I18n, Language};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SortMode {
    Name,
    SizeDesc,
    Kind,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SearchScope {
    CurrentFolder,
    Subfolders,
    WholeDisk,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RightTab {
    Preview,
    Extensions,
}

pub enum ArchiveEntryPreview {
    Loading { name: String },
    Text { name: String, content: String, truncated: bool },
    Image { name: String, size_bytes: u64, width: u32, height: u32, texture: egui::TextureHandle },
    Binary { name: String, size_bytes: u64, hex_header: String },
    Error { name: String, message: String },
}

pub struct ArchivePreview {
    pub path: PathBuf,
    pub name: String,
    pub size_bytes: u64,
    pub entries: Vec<ArchiveEntryInfo>,
    pub truncated: bool,
    pub selected: Option<ArchiveEntryPreview>,
}

pub enum PreviewContent {
    Empty,
    Loading,
    Text { name: String, content: String, truncated: bool },
    Image { name: String, size_bytes: u64, width: u32, height: u32, texture: egui::TextureHandle },
    Folder { name: String, total_bytes: u64, type_count: usize },
    Binary { name: String, size_bytes: u64, hex_header: String },
    Archive(ArchivePreview),
    Error(String),
}

#[derive(Clone)]
pub struct DiskInfo {
    pub mount_point: PathBuf,
    pub total_bytes: u64,
    pub available_bytes: u64,
}

pub struct AppState {
    pub lang: Language,
    pub current_path: PathBuf,
    pub path_text: String,
    pub back_stack: Vec<PathBuf>,
    pub forward_stack: Vec<PathBuf>,
    pub entries: Vec<FileItem>,
    pub selected: HashSet<PathBuf>,
    pub selection_anchor: Option<PathBuf>,
    pub focus_search: bool,
    pub sort_mode: SortMode,
    pub search_scope: SearchScope,
    pub search_text: String,
    pub extension_filter: Option<String>,
    pub show_right_panel: bool,
    pub right_tab: RightTab,
    pub preview: PreviewContent,
    pub global_results: Vec<FileItem>,
    pub searching: bool,
    pub disks: Vec<DiskInfo>,
    pub error_message: Option<String>,
    pub size_cache: HashMap<PathBuf, u64>,
    pub ext_cache: HashMap<PathBuf, HashMap<String, ExtensionStat>>,
    pub calculating: bool,

    preview_rx: Option<Receiver<PreviewResult>>,
    search_rx: Option<Receiver<FileItem>>,
    search_cancel: Option<Arc<AtomicBool>>,
    scan_rx: Option<Receiver<(PathBuf, ScanResult)>>,
}

impl Default for AppState {
    fn default() -> Self {
        let initial = std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("C:\\"));

        let mut state = Self {
            lang: Language::default(), // Spanish by default
            current_path: initial.clone(),
            path_text: initial.to_string_lossy().to_string(),
            back_stack: Vec::new(),
            forward_stack: Vec::new(),
            entries: Vec::new(),
            selected: HashSet::new(),
            selection_anchor: None,
            focus_search: false,
            sort_mode: SortMode::SizeDesc,
            search_scope: SearchScope::CurrentFolder,
            search_text: String::new(),
            extension_filter: None,
            show_right_panel: true,
            right_tab: RightTab::Preview,
            preview: PreviewContent::Empty,
            global_results: Vec::new(),
            searching: false,
            disks: Self::read_disks(),
            error_message: None,
            size_cache: HashMap::new(),
            ext_cache: HashMap::new(),
            calculating: false,
            preview_rx: None,
            search_rx: None,
            search_cancel: None,
            scan_rx: None,
        };
        state.navigate_to(initial, false);
        state
    }
}

impl AppState {
    pub fn i18n(&self) -> I18n {
        I18n::new(self.lang)
    }

    pub fn apply(&mut self, action: Action, ctx: &egui::Context) {
        match action {
            Action::NavigateTo(path) => {
                if self.is_global_search_mode() {
                    self.search_scope = SearchScope::CurrentFolder;
                    self.search_text.clear();
                    self.run_global_search();
                }
                self.navigate_to(path, true);
            }
            Action::NavigateDirect(path) => self.navigate_to(path, true),
            Action::GoBack => self.go_back(),
            Action::GoForward => self.go_forward(),
            Action::GoUp => {
                if let Some(parent) = self.current_path.parent() {
                    self.navigate_to(parent.to_path_buf(), true);
                }
            }
            Action::ChangeSort(mode) => { self.sort_mode = mode; self.apply_sort(); }
            Action::ClickItem { item, ctrl, shift } => self.handle_item_click(&item, ctrl, shift),
            Action::OpenItem(item) => {
                if item.is_dir {
                    if self.is_global_search_mode() {
                        self.search_scope = SearchScope::CurrentFolder;
                        self.search_text.clear();
                        self.run_global_search();
                    }
                    self.navigate_to(item.path, true);
                } else {
                    let _ = open::that(&item.path);
                }
            }
            Action::OpenArchiveEntry { archive_path, entry_index, entry_name } => {
                if let PreviewContent::Archive(archive) = &mut self.preview {
                    archive.selected = Some(ArchiveEntryPreview::Loading { name: entry_name.clone() });
                }
                let (tx, rx) = mpsc::channel();
                self.preview_rx = Some(rx);
                load_archive_entry_async(archive_path, entry_index, entry_name, tx, self.i18n());
            }
            Action::CloseArchiveEntry => {
                if let PreviewContent::Archive(archive) = &mut self.preview {
                    archive.selected = None;
                }
                self.preview_rx = None;
            }
            Action::OpenLocation(parent) => {
                self.search_scope = SearchScope::CurrentFolder;
                self.search_text.clear();
                self.run_global_search();
                self.navigate_to(parent, true);
            }
            Action::DeleteItems(paths) => self.delete_items(paths),
            Action::SetExtensionFilter(ext) => self.extension_filter = ext,
            Action::ClearFilters => { self.extension_filter = None; self.search_text.clear(); self.run_global_search(); }
            Action::ChangeSearch(text) => {
                self.search_text = text;
                if self.search_scope != SearchScope::CurrentFolder { self.run_global_search(); }
            }
            Action::ChangeSearchScope(scope) => { self.search_scope = scope; self.run_global_search(); }
            Action::ForceRecalc => self.force_recalc(),
            Action::ToggleRightPanel => self.show_right_panel = !self.show_right_panel,
            Action::ChangeRightTab(tab) => self.right_tab = tab,
            Action::UpdatePathText(t) => self.path_text = t,
            Action::ConfirmPathText => {
                let new_path = PathBuf::from(self.path_text.trim());
                if new_path.exists() && new_path.is_dir() {
                    self.navigate_to(new_path, true);
                } else {
                    self.error_message = Some(self.i18n().path_not_found(self.path_text.trim()));
                }
            }
            Action::SelectAll => {
                let visible: Vec<PathBuf> = if self.is_global_search_mode() {
                    self.global_results.iter().filter(|i| self.matches_filters(i)).map(|i| i.path.clone()).collect()
                } else {
                    self.entries.iter().filter(|i| self.matches_filters(i)).map(|i| i.path.clone()).collect()
                };
                self.selected = visible.into_iter().collect();
            }
            Action::Escape => {
                if self.is_global_search_mode() || !self.search_text.is_empty() {
                    self.search_text.clear();
                    self.run_global_search();
                } else {
                    self.selected.clear();
                    self.selection_anchor = None;
                }
            }
            Action::DeleteSelected => {
                if !self.selected.is_empty() {
                    let paths: Vec<PathBuf> = self.selected.iter().cloned().collect();
                    self.delete_items(paths);
                }
            }
            Action::FocusSearch => self.focus_search = true,
            Action::ToggleLanguage => {
                self.lang = match self.lang { Language::Spanish => Language::English, Language::English => Language::Spanish };
                // refresh kind labels for current entries/results
                let i18n = self.i18n();
                for item in &mut self.entries { item.kind_label = fs::classify_kind(item.is_dir, &item.extension, &i18n); }
                for item in &mut self.global_results { item.kind_label = fs::classify_kind(item.is_dir, &item.extension, &i18n); }
            }
        }
        let _ = ctx;
    }

    pub fn poll_async(&mut self, ctx: &egui::Context) {
        // scan results
        let mut scans_received = 0;
        let mut scan_done = false;
        if let Some(rx) = &self.scan_rx {
            while scans_received < 50 {
                match rx.try_recv() {
                    Ok((path, result)) => {
                        let root_total = result.folder_sizes.get(&path).cloned().unwrap_or(0);
                        self.size_cache.insert(path, root_total);
                        for (k, v) in result.folder_sizes { self.size_cache.insert(k, v); }
                        for (folder, map) in result.extensions_by_folder { self.ext_cache.insert(folder, map); }
                        scans_received += 1;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => { scan_done = true; break; }
                }
            }
        }
        if scans_received > 0 {
            for item in &mut self.entries {
                if item.is_dir {
                    if let Some(&b) = self.size_cache.get(&item.path) { item.size_bytes = b; }
                }
            }
            self.apply_sort();
            ctx.request_repaint();
        }
        if scan_done { self.calculating = false; self.scan_rx = None; }

        // global search results
        let mut new_results = false;
        if let Some(rx) = &self.search_rx {
            for _ in 0..100 {
                match rx.try_recv() {
                    Ok(item) => { self.global_results.push(item); new_results = true; }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => { self.searching = false; self.search_rx = None; break; }
                }
            }
        }
        if new_results { self.apply_sort(); ctx.request_repaint(); }

        // preview
        if let Some(rx) = &self.preview_rx {
            if let Ok(result) = rx.try_recv() {
                match result {
                    PreviewResult::Text { name, content, truncated } => {
                        self.preview = PreviewContent::Text { name, content, truncated };
                    }
                    PreviewResult::Binary { name, size_bytes, hex_header } => {
                        self.preview = PreviewContent::Binary { name, size_bytes, hex_header };
                    }
                    PreviewResult::Error(e) => self.preview = PreviewContent::Error(e),
                    PreviewResult::ImageRaw { name, size_bytes, width, height, color_image } => {
                        let texture = ctx.load_texture(format!("preview_{}", name), color_image, egui::TextureOptions::LINEAR);
                        self.preview = PreviewContent::Image { name, size_bytes, width, height, texture };
                    }
                    PreviewResult::Archive { path, name, size_bytes, entries, truncated } => {
                        self.preview = PreviewContent::Archive(ArchivePreview {
                            path,
                            name,
                            size_bytes,
                            entries,
                            truncated,
                            selected: None,
                        });
                    }
                    PreviewResult::ArchiveEntry { archive_path, entry_index, entry_name, content } => {
                        if let PreviewContent::Archive(archive) = &mut self.preview {
                            if archive.path == archive_path {
                                let selected = match content {
                                    ArchiveEntryContent::Text { content, truncated } => {
                                        ArchiveEntryPreview::Text { name: entry_name, content, truncated }
                                    }
                                    ArchiveEntryContent::Binary { size_bytes, hex_header } => {
                                        ArchiveEntryPreview::Binary { name: entry_name, size_bytes, hex_header }
                                    }
                                    ArchiveEntryContent::Error(message) => {
                                        ArchiveEntryPreview::Error { name: entry_name, message }
                                    }
                                    ArchiveEntryContent::Image { size_bytes, width, height, color_image } => {
                                        let texture = ctx.load_texture(
                                            format!("archive_{}_{}", archive_path.display(), entry_index),
                                            color_image,
                                            egui::TextureOptions::LINEAR,
                                        );
                                        ArchiveEntryPreview::Image { name: entry_name, size_bytes, width, height, texture }
                                    }
                                };
                                archive.selected = Some(selected);
                            }
                        }
                    }
                }
                self.preview_rx = None;
                ctx.request_repaint();
            }
        }

        if self.calculating || self.searching { ctx.request_repaint(); }
    }

    fn read_disks() -> Vec<DiskInfo> {
        let disks = Disks::new_with_refreshed_list();
        disks.iter().map(|d| DiskInfo {
            mount_point: d.mount_point().to_path_buf(),
            total_bytes: d.total_space(),
            available_bytes: d.available_space(),
        }).collect()
    }

    fn apply_sort(&mut self) {
        fn sort(items: &mut [FileItem], mode: SortMode) {
            match mode {
                SortMode::Name => items.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))),
                SortMode::SizeDesc => items.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))),
                SortMode::Kind => items.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.extension.cmp(&b.extension)).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))),
            }
        }
        sort(&mut self.entries, self.sort_mode);
        sort(&mut self.global_results, self.sort_mode);
    }

    fn navigate_to(&mut self, new_path: PathBuf, push_history: bool) {
        let i18n = self.i18n();
        match scanner_mod::list_directory(&new_path, &i18n) {
            Ok(mut items) => {
                if push_history && self.current_path != new_path {
                    self.back_stack.push(self.current_path.clone());
                    self.forward_stack.clear();
                }
                for item in &mut items {
                    if item.is_dir {
                        if let Some(&cached) = self.size_cache.get(&item.path) { item.size_bytes = cached; }
                    }
                }
                self.current_path = new_path.clone();
                self.path_text = new_path.to_string_lossy().to_string();
                self.entries = items;
                self.selected.clear();
                self.selection_anchor = None;
                self.preview = PreviewContent::Empty;
                self.error_message = None;
                self.apply_sort();
                self.start_scan();
                if self.search_scope == SearchScope::Subfolders && !self.search_text.trim().is_empty() {
                    self.run_global_search();
                }
            }
            Err(err) => self.error_message = Some(err),
        }
    }

    fn go_back(&mut self) {
        if let Some(prev) = self.back_stack.pop() {
            self.forward_stack.push(self.current_path.clone());
            self.navigate_to(prev, false);
        }
    }
    fn go_forward(&mut self) {
        if let Some(next) = self.forward_stack.pop() {
            self.back_stack.push(self.current_path.clone());
            self.navigate_to(next, false);
        }
    }

    fn handle_item_click(&mut self, item: &FileItem, ctrl: bool, shift: bool) {
        if ctrl {
            if !self.selected.remove(&item.path) {
                self.selected.insert(item.path.clone());
                self.selection_anchor = Some(item.path.clone());
                self.request_preview(item);
            }
        } else if shift {
            if let Some(anchor) = self.selection_anchor.clone() {
                let visible: Vec<FileItem> = if self.is_global_search_mode() {
                    self.global_results.iter().filter(|i| self.matches_filters(i)).cloned().collect()
                } else {
                    self.entries.iter().filter(|i| self.matches_filters(i)).cloned().collect()
                };
                let a = visible.iter().position(|i| i.path == anchor);
                let b = visible.iter().position(|i| i.path == item.path);
                if let (Some(a), Some(b)) = (a, b) {
                    let (start, end) = if a <= b { (a, b) } else { (b, a) };
                    self.selected.clear();
                    for e in &visible[start..=end] { self.selected.insert(e.path.clone()); }
                    self.request_preview(item);
                }
            } else {
                self.selected.clear(); self.selected.insert(item.path.clone()); self.selection_anchor = Some(item.path.clone()); self.request_preview(item);
            }
        } else {
            self.selected.clear(); self.selected.insert(item.path.clone()); self.selection_anchor = Some(item.path.clone()); self.request_preview(item);
        }
    }

    fn request_preview(&mut self, item: &FileItem) {
        self.show_right_panel = true;
        self.right_tab = RightTab::Preview;
        if item.is_dir {
            let total = *self.size_cache.get(&item.path).unwrap_or(&item.size_bytes);
            let type_count = self.ext_cache.get(&item.path).map(|m| m.len()).unwrap_or(0);
            self.preview = PreviewContent::Folder { name: item.name.clone(), total_bytes: total, type_count };
            self.preview_rx = None;
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.preview_rx = Some(rx);
        self.preview = PreviewContent::Loading;
        load_preview_async(item, tx, self.i18n());
    }

    fn run_global_search(&mut self) {
        if let Some(flag) = self.search_cancel.take() { flag.store(true, Ordering::Relaxed); }
        self.global_results.clear();
        if self.search_scope == SearchScope::CurrentFolder || self.search_text.trim().is_empty() {
            self.searching = false; self.search_rx = None; return;
        }
        let root = match self.search_scope {
            SearchScope::WholeDisk => self.current_disk().map(|d| d.mount_point.clone()).unwrap_or_else(|| self.current_path.clone()),
            _ => self.current_path.clone(),
        };
        let (tx, rx) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        self.search_rx = Some(rx);
        self.search_cancel = Some(cancel.clone());
        self.searching = true;
        let query = self.search_text.clone();
        let i18n = self.i18n();
        thread::spawn(move || { search_recursive(root, query, tx, cancel, i18n); });
    }

    fn start_scan(&mut self) {
        let pending: Vec<PathBuf> = self.entries.iter()
            .filter(|i| i.is_dir && !self.size_cache.contains_key(&i.path))
            .map(|i| i.path.clone()).collect();
        if pending.is_empty() { self.calculating = false; self.scan_rx = None; return; }
        let (tx, rx) = mpsc::channel();
        self.scan_rx = Some(rx);
        self.calculating = true;
        let no_ext = self.i18n().no_extension().to_string();
        thread::spawn(move || {
            for path in pending {
                let result = scanner_mod::compute_tree(&path, &no_ext);
                if tx.send((path, result)).is_err() { break; }
            }
        });
    }

    fn force_recalc(&mut self) {
        self.disks = Self::read_disks();
        let prefix = self.current_path.clone();
        self.size_cache.retain(|p, _| !p.starts_with(&prefix));
        self.ext_cache.retain(|p, _| !p.starts_with(&prefix));
        self.navigate_to(prefix, false);
    }

    fn invalidate_ancestors(&mut self, modified: &std::path::Path) {
        self.size_cache.retain(|p, _| !p.starts_with(modified));
        self.ext_cache.retain(|p, _| !p.starts_with(modified));
        for a in modified.ancestors() { self.size_cache.remove(a); self.ext_cache.remove(a); }
    }

    pub fn current_disk(&self) -> Option<&DiskInfo> {
        self.disks.iter().filter(|d| self.current_path.starts_with(&d.mount_point)).max_by_key(|d| d.mount_point.as_os_str().len())
    }

    pub fn matches_filters(&self, item: &FileItem) -> bool {
        if let Some(ref ext_filter) = self.extension_filter {
            if !item.is_dir {
                let item_ext = if item.extension.is_empty() { self.i18n().no_extension() } else { item.extension.as_str() };
                // compare against stored key (which may be localized "(sin extensión)" / "(no extension)")
                let no_ext_es = "(sin extensión)";
                let no_ext_en = "(no extension)";
                let filter_is_no_ext = ext_filter == no_ext_es || ext_filter == no_ext_en;
                let item_is_no_ext = item_ext == no_ext_es || item_ext == no_ext_en;
                if filter_is_no_ext {
                    if !item_is_no_ext { return false; }
                } else if item_ext != ext_filter {
                    return false;
                }
            }
        }
        if self.search_scope != SearchScope::CurrentFolder { return true; }
        let q = self.search_text.trim().to_lowercase();
        if q.is_empty() { return true; }
        for token in q.split_whitespace() {
            if token.starts_with('>') {
                if let Some(min) = parse_min_size(token) { if item.size_bytes < min { return false; } continue; }
            }
            if let Some(ext_q) = token.strip_prefix("ext:").or_else(|| token.strip_prefix('.')) {
                if !ext_q.is_empty() { if item.is_dir || !item.extension.contains(ext_q) { return false; } continue; }
            }
            if !item.name.to_lowercase().contains(token) && !item.kind_label.to_lowercase().contains(token) { return false; }
        }
        true
    }

    pub fn is_global_search_mode(&self) -> bool {
        self.search_scope != SearchScope::CurrentFolder && !self.search_text.trim().is_empty()
    }

    pub fn extension_summary(&self) -> Vec<ExtensionStat> {
        let mut acc: HashMap<String, ExtensionStat> = HashMap::new();
        let no_ext = self.i18n().no_extension().to_string();
        for item in &self.entries {
            if item.is_dir {
                if let Some(map) = self.ext_cache.get(&item.path) {
                    for (ext, st) in map {
                        let e = acc.entry(ext.clone()).or_insert_with(|| ExtensionStat { extension: ext.clone(), count: 0, total_bytes: 0 });
                        e.count += st.count; e.total_bytes += st.total_bytes;
                    }
                }
            } else {
                let ext = if item.extension.is_empty() { no_ext.clone() } else { item.extension.clone() };
                let e = acc.entry(ext.clone()).or_insert_with(|| ExtensionStat { extension: ext, count: 0, total_bytes: 0 });
                e.count += 1; e.total_bytes += item.size_bytes;
            }
        }
        let mut list: Vec<ExtensionStat> = acc.into_values().collect();
        list.sort_by(|a, b| b.total_bytes.cmp(&a.total_bytes));
        list
    }

    fn delete_items(&mut self, paths: Vec<PathBuf>) {
        if paths.is_empty() { return; }
        let i18n = self.i18n();
        for path in &paths {
            match fs::send_to_trash(path, &i18n) {
                Ok(()) => { self.invalidate_ancestors(path); self.global_results.retain(|i| &i.path != path); }
                Err(e) => self.error_message = Some(e),
            }
        }
        self.selected.clear();
        self.selection_anchor = None;
        let current = self.current_path.clone();
        self.navigate_to(current, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn test_state(initial: PathBuf) -> AppState {
        let mut state = AppState {
            lang: Language::Spanish,
            current_path: initial.clone(),
            path_text: initial.to_string_lossy().to_string(),
            back_stack: Vec::new(),
            forward_stack: Vec::new(),
            entries: Vec::new(),
            selected: HashSet::new(),
            selection_anchor: None,
            focus_search: false,
            sort_mode: SortMode::SizeDesc,
            search_scope: SearchScope::CurrentFolder,
            search_text: String::new(),
            extension_filter: None,
            show_right_panel: true,
            right_tab: RightTab::Preview,
            preview: PreviewContent::Empty,
            global_results: Vec::new(),
            searching: false,
            disks: Vec::new(),
            error_message: None,
            size_cache: HashMap::new(),
            ext_cache: HashMap::new(),
            calculating: false,
            preview_rx: None,
            search_rx: None,
            search_cancel: None,
            scan_rx: None,
        };
        state.navigate_to(initial, false);
        state
    }

    #[test]
    fn test_navigation_history_and_up() {
        let dir = tempdir().unwrap();
        let root = dir.path().to_path_buf();
        let sub = root.join("sub");
        std::fs::create_dir(&sub).unwrap();

        let ctx = egui::Context::default();
        let mut state = test_state(root.clone());
        assert_eq!(state.current_path, root);

        state.apply(Action::NavigateTo(sub.clone()), &ctx);
        assert_eq!(state.current_path, sub);
        assert_eq!(state.back_stack, vec![root.clone()]);

        state.apply(Action::GoBack, &ctx);
        assert_eq!(state.current_path, root);
        assert_eq!(state.forward_stack, vec![sub.clone()]);

        state.apply(Action::GoForward, &ctx);
        assert_eq!(state.current_path, sub);

        state.apply(Action::GoUp, &ctx);
        assert_eq!(state.current_path, root);
    }

    #[test]
    fn test_filters_and_extension_summary() {
        let dir = tempdir().unwrap();
        let root = dir.path().to_path_buf();
        std::fs::write(root.join("big.zip"), vec![0u8; 2048]).unwrap();
        std::fs::write(root.join("note.txt"), b"hi").unwrap();
        std::fs::write(root.join("README"), b"readme").unwrap();

        let ctx = egui::Context::default();
        let mut state = test_state(root);

        let summary = state.extension_summary();
        assert_eq!(summary[0].extension, "zip");
        assert_eq!(summary[0].total_bytes, 2048);

        state.apply(Action::SetExtensionFilter(Some("zip".to_string())), &ctx);
        let visible: Vec<&str> = state.entries.iter().filter(|i| state.matches_filters(i)).map(|i| i.name.as_str()).collect();
        assert_eq!(visible, vec!["big.zip"]);

        state.apply(Action::SetExtensionFilter(Some("(sin extensión)".to_string())), &ctx);
        let no_ext_visible: Vec<&str> = state.entries.iter().filter(|i| state.matches_filters(i)).map(|i| i.name.as_str()).collect();
        assert_eq!(no_ext_visible, vec!["README"]);

        state.apply(Action::SetExtensionFilter(None), &ctx);
        state.apply(Action::ChangeSearch(">1kb ext:zip".to_string()), &ctx);
        let query_visible: Vec<&str> = state.entries.iter().filter(|i| state.matches_filters(i)).map(|i| i.name.as_str()).collect();
        assert_eq!(query_visible, vec!["big.zip"]);
    }

    #[test]
    fn test_sort_and_language_toggle() {
        let dir = tempdir().unwrap();
        let root = dir.path().to_path_buf();
        std::fs::write(root.join("b.txt"), vec![0u8; 50]).unwrap();
        std::fs::write(root.join("a.rs"), vec![0u8; 10]).unwrap();

        let ctx = egui::Context::default();
        let mut state = test_state(root);

        // Default is SizeDesc
        assert_eq!(state.entries[0].name, "b.txt");

        state.apply(Action::ChangeSort(SortMode::Name), &ctx);
        assert_eq!(state.entries[0].name, "a.rs");

        assert_eq!(state.lang, Language::Spanish);
        state.apply(Action::ToggleLanguage, &ctx);
        assert_eq!(state.lang, Language::English);
        assert_eq!(state.entries[0].kind_label, I18n::new(Language::English).source_code("RS"));
    }

    #[test]
    fn test_archive_entry_open_and_close_flow() {
        let dir = tempdir().unwrap();
        let root = dir.path().to_path_buf();
        let zip_path = root.join("pack.zip");
        {
            let file = std::fs::File::create(&zip_path).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            zip.start_file("msg.txt", zip::write::SimpleFileOptions::default()).unwrap();
            std::io::Write::write_all(&mut zip, b"inside").unwrap();
            zip.finish().unwrap();
        }

        let ctx = egui::Context::default();
        let mut state = test_state(root);
        state.preview = PreviewContent::Archive(ArchivePreview {
            path: zip_path.clone(),
            name: "pack.zip".to_string(),
            size_bytes: 100,
            entries: vec![ArchiveEntryInfo {
                name: "msg.txt".to_string(),
                is_dir: false,
                size_bytes: 6,
                compressed_bytes: 6,
            }],
            truncated: false,
            selected: None,
        });

        state.apply(
            Action::OpenArchiveEntry {
                archive_path: zip_path,
                entry_index: 0,
                entry_name: "msg.txt".to_string(),
            },
            &ctx,
        );

        // Wait briefly for worker thread and poll
        for _ in 0..50 {
            state.poll_async(&ctx);
            if let PreviewContent::Archive(ref a) = state.preview {
                if matches!(a.selected, Some(ArchiveEntryPreview::Text { .. })) {
                    break;
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }

        match &state.preview {
            PreviewContent::Archive(a) => match &a.selected {
                Some(ArchiveEntryPreview::Text { name, content, truncated }) => {
                    assert_eq!(name, "msg.txt");
                    assert_eq!(content, "inside");
                    assert!(!truncated);
                }
                _ => panic!("expected loaded text archive entry"),
            },
            _ => panic!("expected archive preview"),
        }

        state.apply(Action::CloseArchiveEntry, &ctx);
        match &state.preview {
            PreviewContent::Archive(a) => assert!(a.selected.is_none()),
            _ => panic!("expected archive preview"),
        }
    }
}
