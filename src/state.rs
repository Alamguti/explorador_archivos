use eframe::egui;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::thread;
use sysinfo::Disks;

use crate::action::Action;
use crate::fs::ops;
use crate::fs::preview_loader::{
    load_archive_entry_async, load_preview_async, ArchiveEntryContent, ArchiveEntryInfo,
    PreviewResult,
};
use crate::fs::scanner as scanner_mod;
use crate::fs::search::{parse_min_size, search_recursive};
use crate::fs::{self, ExtensionStat, FileItem, ScanResult};
use crate::i18n::{I18n, Language};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum SortMode {
    Name,
    SizeDesc,
    Kind,
    Modified,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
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
    Loading {
        name: String,
    },
    Text {
        name: String,
        content: String,
        truncated: bool,
    },
    Image {
        name: String,
        size_bytes: u64,
        width: u32,
        height: u32,
        texture: egui::TextureHandle,
    },
    Binary {
        name: String,
        size_bytes: u64,
        hex_header: String,
    },
    Error {
        name: String,
        message: String,
    },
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
    Text {
        name: String,
        content: String,
        truncated: bool,
    },
    Image {
        name: String,
        size_bytes: u64,
        width: u32,
        height: u32,
        texture: egui::TextureHandle,
    },
    Folder {
        name: String,
        total_bytes: u64,
        type_count: usize,
    },
    Binary {
        name: String,
        size_bytes: u64,
        hex_header: String,
    },
    Archive(ArchivePreview),
    Error(String),
}

#[derive(Clone, Debug)]
pub struct ClipboardState {
    pub paths: Vec<PathBuf>,
    pub is_cut: bool,
}

pub enum ModalKind {
    NewFolder,
    Rename(PathBuf),
    Delete(Vec<PathBuf>),
}

pub struct ModalState {
    pub kind: ModalKind,
    pub input: String,
}

#[derive(Clone)]
pub struct DiskInfo {
    pub mount_point: PathBuf,
    pub total_bytes: u64,
    pub available_bytes: u64,
}

enum ZipOpResult {
    Info(String),
    Error(String),
}

enum CopyMessage {
    Progress(ops::CopyProgress),
    Done(Result<ops::CopyOutcome, String>),
}

#[derive(Serialize, Deserialize)]
struct SavedSettings {
    lang: Language,
    current_path: PathBuf,
    sort_mode: SortMode,
    sort_descending: bool,
    search_scope: SearchScope,
    show_hidden: bool,
    show_right_panel: bool,
}

#[derive(Default)]
pub struct IconCache {
    textures: HashMap<String, Option<egui::TextureHandle>>,
    pending: HashSet<String>,
}

impl IconCache {
    pub fn get(&self, key: &str) -> Option<Option<egui::TextureHandle>> {
        self.textures.get(key).cloned()
    }
    pub fn mark_pending(&mut self, key: String) {
        self.pending.insert(key);
    }
    pub fn is_pending(&self, key: &str) -> bool {
        self.pending.contains(key)
    }
    pub fn insert(&mut self, key: String, tex: Option<egui::TextureHandle>) {
        self.pending.remove(&key);
        self.textures.insert(key, tex);
    }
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
    pub sort_descending: bool,
    pub search_scope: SearchScope,
    pub search_text: String,
    pub extension_filter: Option<String>,
    pub show_hidden: bool,
    pub show_right_panel: bool,
    pub right_tab: RightTab,
    pub preview: PreviewContent,
    pub archive_filter: String,
    pub clipboard: Option<ClipboardState>,
    pub modal: Option<ModalState>,
    pub info_message: Option<String>,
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
    zip_op_rx: Option<Receiver<ZipOpResult>>,
    pub copy_progress: Option<ops::CopyProgress>,
    copy_rx: Option<Receiver<CopyMessage>>,
    copy_cancel: Option<Arc<AtomicBool>>,
    copy_is_cut: bool,
    copy_destination: Option<PathBuf>,
    pub icon_cache: IconCache,
    icon_tx: Option<mpsc::Sender<(String, Option<egui::ColorImage>)>>,
    icon_rx: Option<Receiver<(String, Option<egui::ColorImage>)>>,
}

fn initial_dir() -> PathBuf {
    if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        return PathBuf::from(home);
    }
    #[cfg(windows)]
    {
        PathBuf::from("C:\\")
    }
    #[cfg(not(windows))]
    {
        PathBuf::from("/")
    }
}

impl Default for AppState {
    fn default() -> Self {
        let initial = initial_dir();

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
            sort_descending: true,
            search_scope: SearchScope::CurrentFolder,
            search_text: String::new(),
            extension_filter: None,
            show_hidden: false,
            show_right_panel: true,
            right_tab: RightTab::Preview,
            preview: PreviewContent::Empty,
            archive_filter: String::new(),
            clipboard: None,
            modal: None,
            info_message: None,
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
            zip_op_rx: None,
            copy_progress: None,
            copy_rx: None,
            copy_cancel: None,
            copy_is_cut: false,
            copy_destination: None,
            icon_cache: IconCache::default(),
            icon_tx: None,
            icon_rx: None,
        };
        state.navigate_to(initial, false);
        state
    }
}

impl AppState {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut state = Self::default();
        if let Some(storage) = cc.storage {
            if let Some(saved) = eframe::get_value::<SavedSettings>(storage, "explorer_settings") {
                state.apply_saved(saved);
            }
        }
        state
    }

    fn apply_saved(&mut self, saved: SavedSettings) {
        self.lang = saved.lang;
        self.sort_mode = saved.sort_mode;
        self.sort_descending = saved.sort_descending;
        self.search_scope = saved.search_scope;
        self.show_hidden = saved.show_hidden;
        self.show_right_panel = saved.show_right_panel;

        let i18n = self.i18n();
        for item in &mut self.entries {
            item.kind_label = fs::classify_kind(item.is_dir, &item.extension, &i18n);
        }
        let path = saved.current_path;
        if path.is_dir() {
            self.navigate_to(path, false);
        } else {
            self.apply_sort();
        }
    }

    pub fn save_settings(&self, storage: &mut dyn eframe::Storage) {
        let saved = SavedSettings {
            lang: self.lang,
            current_path: self.current_path.clone(),
            sort_mode: self.sort_mode,
            sort_descending: self.sort_descending,
            search_scope: self.search_scope,
            show_hidden: self.show_hidden,
            show_right_panel: self.show_right_panel,
        };
        eframe::set_value(storage, "explorer_settings", &saved);
    }

    pub fn is_copying(&self) -> bool {
        self.copy_progress.is_some()
    }

    pub fn is_moving(&self) -> bool {
        self.copy_is_cut
    }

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
            Action::ChangeSort(mode) => {
                if self.sort_mode == mode {
                    self.sort_descending = !self.sort_descending;
                } else {
                    self.sort_mode = mode;
                    self.sort_descending = matches!(mode, SortMode::SizeDesc | SortMode::Modified);
                }
                self.apply_sort();
            }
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
                    self.open_path(&item.path);
                }
            }
            Action::OpenPath(path) => self.open_path(&path),
            Action::OpenArchiveEntry {
                archive_path,
                entry_index,
                entry_name,
            } => {
                if let PreviewContent::Archive(archive) = &mut self.preview {
                    archive.selected = Some(ArchiveEntryPreview::Loading {
                        name: entry_name.clone(),
                    });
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
            Action::MoveSelection(delta) => self.move_selection(delta),
            Action::ToggleHidden => {
                self.show_hidden = !self.show_hidden;
                self.selected.clear();
                self.selection_anchor = None;
            }
            Action::CopySelected => {
                let paths = self.selected_paths();
                self.set_clipboard(paths, false);
            }
            Action::CutSelected => {
                let paths = self.selected_paths();
                self.set_clipboard(paths, true);
            }
            Action::CopyItems(paths) => self.set_clipboard(paths, false),
            Action::CutItems(paths) => self.set_clipboard(paths, true),
            Action::PasteItems => self.paste_clipboard(),
            Action::CancelCopy => self.cancel_copy(),
            Action::CopyPath(path) => {
                ctx.copy_text(path.to_string_lossy().to_string());
                self.info_message = Some(self.i18n().path_copied().to_string());
            }
            Action::PromptNewFolder => {
                self.error_message = None;
                self.modal = Some(ModalState {
                    kind: ModalKind::NewFolder,
                    input: self.i18n().new_folder_default().to_string(),
                });
            }
            Action::PromptRename(path) => {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                self.error_message = None;
                self.modal = Some(ModalState {
                    kind: ModalKind::Rename(path),
                    input: name,
                });
            }
            Action::PromptDelete(paths) => {
                if !paths.is_empty() {
                    self.error_message = None;
                    self.modal = Some(ModalState {
                        kind: ModalKind::Delete(paths),
                        input: String::new(),
                    });
                }
            }
            Action::UpdateModalInput(text) => {
                if let Some(modal) = &mut self.modal {
                    modal.input = text;
                }
            }
            Action::ConfirmModal => self.confirm_modal(),
            Action::CancelModal => self.modal = None,
            Action::CompressToZip(paths) => self.start_compress(paths),
            Action::ExtractZipAll(zip_path) => self.start_extract_all(zip_path),
            Action::ExtractZipEntry {
                archive_path,
                entry_index,
            } => self.start_extract_entry(archive_path, entry_index),
            Action::OpenZipEntryExternal {
                archive_path,
                entry_index,
            } => self.start_open_zip_entry(archive_path, entry_index),
            Action::UpdateArchiveFilter(text) => self.archive_filter = text,
            Action::SetExtensionFilter(ext) => self.extension_filter = ext,
            Action::ClearFilters => {
                self.extension_filter = None;
                self.search_text.clear();
                self.run_global_search();
            }
            Action::ChangeSearch(text) => {
                self.search_text = text;
                if self.search_scope != SearchScope::CurrentFolder {
                    self.run_global_search();
                }
            }
            Action::ChangeSearchScope(scope) => {
                self.search_scope = scope;
                self.run_global_search();
            }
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
                self.selected = self
                    .visible_items()
                    .into_iter()
                    .map(|i| i.path.clone())
                    .collect();
            }
            Action::Escape => {
                if self.modal.is_some() {
                    self.modal = None;
                } else if self.is_global_search_mode() || !self.search_text.is_empty() {
                    self.search_text.clear();
                    self.run_global_search();
                } else {
                    self.selected.clear();
                    self.selection_anchor = None;
                }
            }
            Action::DeleteSelected => {
                let paths = self.selected_paths();
                if !paths.is_empty() {
                    self.modal = Some(ModalState {
                        kind: ModalKind::Delete(paths),
                        input: String::new(),
                    });
                }
            }
            Action::FocusSearch => self.focus_search = true,
            Action::ToggleLanguage => {
                self.lang = match self.lang {
                    Language::Spanish => Language::English,
                    Language::English => Language::Spanish,
                };
                // refresh kind labels for current entries/results
                let i18n = self.i18n();
                for item in &mut self.entries {
                    item.kind_label = fs::classify_kind(item.is_dir, &item.extension, &i18n);
                }
                for item in &mut self.global_results {
                    item.kind_label = fs::classify_kind(item.is_dir, &item.extension, &i18n);
                }
                if let Some(modal) = &mut self.modal {
                    if matches!(modal.kind, ModalKind::NewFolder)
                        && (modal.input == "Nueva carpeta" || modal.input == "New folder")
                    {
                        modal.input = i18n.new_folder_default().to_string();
                    }
                }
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
                        for (k, v) in result.folder_sizes {
                            self.size_cache.insert(k, v);
                        }
                        for (folder, map) in result.extensions_by_folder {
                            self.ext_cache.insert(folder, map);
                        }
                        scans_received += 1;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        scan_done = true;
                        break;
                    }
                }
            }
        }
        if scans_received > 0 {
            for item in &mut self.entries {
                if item.is_dir {
                    if let Some(&b) = self.size_cache.get(&item.path) {
                        item.size_bytes = b;
                    }
                }
            }
            self.apply_sort();
            ctx.request_repaint();
        }
        if scan_done {
            self.calculating = false;
            self.scan_rx = None;
        }

        // global search results
        let mut new_results = false;
        if let Some(rx) = &self.search_rx {
            for _ in 0..100 {
                match rx.try_recv() {
                    Ok(item) => {
                        self.global_results.push(item);
                        new_results = true;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        self.searching = false;
                        self.search_rx = None;
                        break;
                    }
                }
            }
        }
        if new_results {
            self.apply_sort();
            ctx.request_repaint();
        }

        // background zip operations
        let mut zip_result: Option<ZipOpResult> = None;
        if let Some(rx) = &self.zip_op_rx {
            match rx.try_recv() {
                Ok(result) => {
                    zip_result = Some(result);
                    self.zip_op_rx = None;
                }
                Err(mpsc::TryRecvError::Empty) => {}
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.zip_op_rx = None;
                }
            }
        }
        if let Some(result) = zip_result {
            let current = self.current_path.clone();
            self.navigate_to(current, false);
            match result {
                ZipOpResult::Info(msg) => self.info_message = Some(msg),
                ZipOpResult::Error(err) => self.error_message = Some(err),
            }
            ctx.request_repaint();
        }

        // copy / move progress
        let mut progress_update = None;
        let mut copy_finished: Option<Result<ops::CopyOutcome, String>> = None;
        let mut copy_disconnected = false;
        if let Some(rx) = &self.copy_rx {
            loop {
                match rx.try_recv() {
                    Ok(CopyMessage::Progress(progress)) => progress_update = Some(progress),
                    Ok(CopyMessage::Done(result)) => {
                        copy_finished = Some(result);
                        break;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        copy_disconnected = true;
                        break;
                    }
                }
            }
        }
        if let Some(progress) = progress_update {
            self.copy_progress = Some(progress);
            ctx.request_repaint();
        }
        if copy_finished.is_some() || copy_disconnected {
            self.copy_rx = None;
            self.copy_cancel = None;
            self.copy_progress = None;
            let is_cut = self.copy_is_cut;
            let dest = self.copy_destination.take();
            match copy_finished {
                Some(Ok(ops::CopyOutcome::Completed(processed))) => {
                    if is_cut {
                        self.clipboard = None;
                    }
                    if let Some(dest) = dest {
                        self.navigate_to(dest, false);
                    }
                    let i18n = self.i18n();
                    self.info_message = Some(format_operation_message(&i18n, processed, is_cut));
                }
                Some(Ok(ops::CopyOutcome::Cancelled)) => {
                    if let Some(dest) = dest {
                        self.navigate_to(dest, false);
                    }
                    self.info_message = Some(self.i18n().operation_cancelled().to_string());
                }
                Some(Err(err)) => {
                    if let Some(dest) = dest {
                        self.navigate_to(dest, false);
                    }
                    self.error_message = Some(err);
                }
                None => {}
            }
            ctx.request_repaint();
        }

        // iconos del sistema
        let mut icon_updates = 0;
        if let Some(rx) = &self.icon_rx {
            while icon_updates < 200 {
                match rx.try_recv() {
                    Ok((key, color_image)) => {
                        let texture = color_image.map(|img| {
                            ctx.load_texture(
                                format!("icon_{}", key),
                                img,
                                egui::TextureOptions::LINEAR,
                            )
                        });
                        self.icon_cache.insert(key, texture);
                        icon_updates += 1;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        self.icon_rx = None;
                        break;
                    }
                }
            }
        }
        if icon_updates > 0 {
            ctx.request_repaint();
        }

        // preview
        if let Some(rx) = &self.preview_rx {
            if let Ok(result) = rx.try_recv() {
                match result {
                    PreviewResult::Text {
                        name,
                        content,
                        truncated,
                    } => {
                        self.preview = PreviewContent::Text {
                            name,
                            content,
                            truncated,
                        };
                    }
                    PreviewResult::Binary {
                        name,
                        size_bytes,
                        hex_header,
                    } => {
                        self.preview = PreviewContent::Binary {
                            name,
                            size_bytes,
                            hex_header,
                        };
                    }
                    PreviewResult::Error(e) => self.preview = PreviewContent::Error(e),
                    PreviewResult::ImageRaw {
                        name,
                        size_bytes,
                        width,
                        height,
                        color_image,
                    } => {
                        let texture = ctx.load_texture(
                            format!("preview_{}", name),
                            color_image,
                            egui::TextureOptions::LINEAR,
                        );
                        self.preview = PreviewContent::Image {
                            name,
                            size_bytes,
                            width,
                            height,
                            texture,
                        };
                    }
                    PreviewResult::Archive {
                        path,
                        name,
                        size_bytes,
                        entries,
                        truncated,
                    } => {
                        self.preview = PreviewContent::Archive(ArchivePreview {
                            path,
                            name,
                            size_bytes,
                            entries,
                            truncated,
                            selected: None,
                        });
                    }
                    PreviewResult::ArchiveEntry {
                        archive_path,
                        entry_index,
                        entry_name,
                        content,
                    } => {
                        if let PreviewContent::Archive(archive) = &mut self.preview {
                            if archive.path == archive_path {
                                let selected = match content {
                                    ArchiveEntryContent::Text { content, truncated } => {
                                        ArchiveEntryPreview::Text {
                                            name: entry_name,
                                            content,
                                            truncated,
                                        }
                                    }
                                    ArchiveEntryContent::Binary {
                                        size_bytes,
                                        hex_header,
                                    } => ArchiveEntryPreview::Binary {
                                        name: entry_name,
                                        size_bytes,
                                        hex_header,
                                    },
                                    ArchiveEntryContent::Error(message) => {
                                        ArchiveEntryPreview::Error {
                                            name: entry_name,
                                            message,
                                        }
                                    }
                                    ArchiveEntryContent::Image {
                                        size_bytes,
                                        width,
                                        height,
                                        color_image,
                                    } => {
                                        let texture = ctx.load_texture(
                                            format!(
                                                "archive_{}_{}",
                                                archive_path.display(),
                                                entry_index
                                            ),
                                            color_image,
                                            egui::TextureOptions::LINEAR,
                                        );
                                        ArchiveEntryPreview::Image {
                                            name: entry_name,
                                            size_bytes,
                                            width,
                                            height,
                                            texture,
                                        }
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

        if self.calculating || self.searching {
            ctx.request_repaint();
        }
    }

    fn read_disks() -> Vec<DiskInfo> {
        let disks = Disks::new_with_refreshed_list();
        disks
            .iter()
            .map(|d| DiskInfo {
                mount_point: d.mount_point().to_path_buf(),
                total_bytes: d.total_space(),
                available_bytes: d.available_space(),
            })
            .collect()
    }

    fn apply_sort(&mut self) {
        fn sort(items: &mut [FileItem], mode: SortMode, descending: bool) {
            items.sort_by(|a, b| {
                let dir_order = b.is_dir.cmp(&a.is_dir);
                let value_order = match mode {
                    SortMode::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                    SortMode::SizeDesc => a.size_bytes.cmp(&b.size_bytes),
                    SortMode::Kind => a
                        .extension
                        .cmp(&b.extension)
                        .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())),
                    SortMode::Modified => a.modified.cmp(&b.modified),
                };
                dir_order.then_with(|| {
                    if descending {
                        value_order.reverse()
                    } else {
                        value_order
                    }
                })
            });
        }
        sort(&mut self.entries, self.sort_mode, self.sort_descending);
        sort(
            &mut self.global_results,
            self.sort_mode,
            self.sort_descending,
        );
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
                        if let Some(&cached) = self.size_cache.get(&item.path) {
                            item.size_bytes = cached;
                        }
                    }
                }
                self.current_path = new_path.clone();
                self.path_text = new_path.to_string_lossy().to_string();
                self.entries = items;
                self.selected.clear();
                self.selection_anchor = None;
                self.preview = PreviewContent::Empty;
                self.archive_filter.clear();
                self.error_message = None;
                self.apply_sort();
                self.start_scan();
                if self.search_scope == SearchScope::Subfolders
                    && !self.search_text.trim().is_empty()
                {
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
                let visible: Vec<FileItem> = self.visible_items().into_iter().cloned().collect();
                let a = visible.iter().position(|i| i.path == anchor);
                let b = visible.iter().position(|i| i.path == item.path);
                if let (Some(a), Some(b)) = (a, b) {
                    let (start, end) = if a <= b { (a, b) } else { (b, a) };
                    self.selected.clear();
                    for e in &visible[start..=end] {
                        self.selected.insert(e.path.clone());
                    }
                    self.request_preview(item);
                }
            } else {
                self.selected.clear();
                self.selected.insert(item.path.clone());
                self.selection_anchor = Some(item.path.clone());
                self.request_preview(item);
            }
        } else {
            self.selected.clear();
            self.selected.insert(item.path.clone());
            self.selection_anchor = Some(item.path.clone());
            self.request_preview(item);
        }
    }

    fn move_selection(&mut self, delta: i32) {
        let visible: Vec<FileItem> = self.visible_items().into_iter().cloned().collect();
        if visible.is_empty() {
            return;
        }
        let current = self
            .selection_anchor
            .as_ref()
            .or_else(|| self.selected.iter().next())
            .and_then(|p| visible.iter().position(|i| &i.path == p));
        let new_index = match current {
            Some(index) => (index as i32 + delta).clamp(0, visible.len() as i32 - 1) as usize,
            None => {
                if delta < 0 {
                    visible.len() - 1
                } else {
                    0
                }
            }
        };
        let item = visible[new_index].clone();
        self.selected.clear();
        self.selected.insert(item.path.clone());
        self.selection_anchor = Some(item.path.clone());
        self.request_preview(&item);
    }

    fn request_preview(&mut self, item: &FileItem) {
        self.show_right_panel = true;
        self.right_tab = RightTab::Preview;
        self.archive_filter.clear();
        if item.is_dir {
            let total = *self.size_cache.get(&item.path).unwrap_or(&item.size_bytes);
            let type_count = self.ext_cache.get(&item.path).map(|m| m.len()).unwrap_or(0);
            self.preview = PreviewContent::Folder {
                name: item.name.clone(),
                total_bytes: total,
                type_count,
            };
            self.preview_rx = None;
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.preview_rx = Some(rx);
        self.preview = PreviewContent::Loading;
        load_preview_async(item, tx, self.i18n());
    }

    fn run_global_search(&mut self) {
        if let Some(flag) = self.search_cancel.take() {
            flag.store(true, Ordering::Relaxed);
        }
        self.global_results.clear();
        if self.search_scope == SearchScope::CurrentFolder || self.search_text.trim().is_empty() {
            self.searching = false;
            self.search_rx = None;
            return;
        }
        let root = match self.search_scope {
            SearchScope::WholeDisk => self
                .current_disk()
                .map(|d| d.mount_point.clone())
                .unwrap_or_else(|| self.current_path.clone()),
            _ => self.current_path.clone(),
        };
        let (tx, rx) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        self.search_rx = Some(rx);
        self.search_cancel = Some(cancel.clone());
        self.searching = true;
        let query = self.search_text.clone();
        let i18n = self.i18n();
        thread::spawn(move || {
            search_recursive(root, query, tx, cancel, i18n);
        });
    }

    fn start_scan(&mut self) {
        let pending: Vec<PathBuf> = self
            .entries
            .iter()
            .filter(|i| i.is_dir && !self.size_cache.contains_key(&i.path))
            .map(|i| i.path.clone())
            .collect();
        if pending.is_empty() {
            self.calculating = false;
            self.scan_rx = None;
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.scan_rx = Some(rx);
        self.calculating = true;
        let no_ext = self.i18n().no_extension().to_string();
        thread::spawn(move || {
            for path in pending {
                let result = scanner_mod::compute_tree(&path, &no_ext);
                if tx.send((path, result)).is_err() {
                    break;
                }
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
        for a in modified.ancestors() {
            self.size_cache.remove(a);
            self.ext_cache.remove(a);
        }
    }

    pub fn current_disk(&self) -> Option<&DiskInfo> {
        self.disks
            .iter()
            .filter(|d| self.current_path.starts_with(&d.mount_point))
            .max_by_key(|d| d.mount_point.as_os_str().len())
    }

    pub fn visible_items(&self) -> Vec<&FileItem> {
        if self.is_global_search_mode() {
            self.global_results
                .iter()
                .filter(|i| self.matches_filters(i))
                .collect()
        } else {
            self.entries
                .iter()
                .filter(|i| self.matches_filters(i))
                .collect()
        }
    }

    pub fn selected_paths(&self) -> Vec<PathBuf> {
        let mut paths: Vec<PathBuf> = self.selected.iter().cloned().collect();
        paths.sort();
        paths
    }

    pub fn matches_filters(&self, item: &FileItem) -> bool {
        if item.is_hidden && !self.show_hidden {
            return false;
        }
        if let Some(ref ext_filter) = self.extension_filter {
            if !item.is_dir {
                let item_ext = if item.extension.is_empty() {
                    self.i18n().no_extension()
                } else {
                    item.extension.as_str()
                };
                // compare against stored key (which may be localized "(sin extensión)" / "(no extension)")
                let no_ext_es = "(sin extensión)";
                let no_ext_en = "(no extension)";
                let filter_is_no_ext = ext_filter == no_ext_es || ext_filter == no_ext_en;
                let item_is_no_ext = item_ext == no_ext_es || item_ext == no_ext_en;
                if filter_is_no_ext {
                    if !item_is_no_ext {
                        return false;
                    }
                } else if item_ext != ext_filter {
                    return false;
                }
            }
        }
        if self.search_scope != SearchScope::CurrentFolder {
            return true;
        }
        let q = self.search_text.trim().to_lowercase();
        if q.is_empty() {
            return true;
        }
        for token in q.split_whitespace() {
            if token.starts_with('>') {
                if let Some(min) = parse_min_size(token) {
                    if item.size_bytes < min {
                        return false;
                    }
                    continue;
                }
            }
            if let Some(ext_q) = token
                .strip_prefix("ext:")
                .or_else(|| token.strip_prefix('.'))
            {
                if !ext_q.is_empty() {
                    if item.is_dir || !item.extension.contains(ext_q) {
                        return false;
                    }
                    continue;
                }
            }
            if !item.name.to_lowercase().contains(token)
                && !item.kind_label.to_lowercase().contains(token)
            {
                return false;
            }
        }
        true
    }

    pub fn is_global_search_mode(&self) -> bool {
        self.search_scope != SearchScope::CurrentFolder && !self.search_text.trim().is_empty()
    }

    pub fn icon_texture(&self, key: &str) -> Option<Option<egui::TextureHandle>> {
        self.icon_cache.get(key)
    }

    pub fn request_visible_icons(&mut self) {
        let items: Vec<FileItem> = self
            .visible_items()
            .into_iter()
            .take(200)
            .cloned()
            .collect();
        let refs: Vec<&FileItem> = items.iter().collect();
        self.request_icons_for(&refs);
    }

    pub fn request_icons_for(&mut self, items: &[&FileItem]) {
        let mut requests = Vec::new();
        for item in items {
            let key = crate::fs::icons::icon_key(&item.path, item.is_dir, &item.extension);
            if self.icon_cache.get(&key).is_some() || self.icon_cache.is_pending(&key) {
                continue;
            }
            self.icon_cache.mark_pending(key.clone());
            requests.push(crate::fs::icons::IconRequest {
                key,
                path: item.path.clone(),
                is_dir: item.is_dir,
                extension: item.extension.clone(),
            });
            if requests.len() >= 120 {
                break;
            }
        }
        if requests.is_empty() {
            return;
        }
        let tx = if let Some(tx) = &self.icon_tx {
            tx.clone()
        } else {
            let (tx, rx) = mpsc::channel();
            self.icon_rx = Some(rx);
            self.icon_tx = Some(tx.clone());
            tx
        };
        crate::fs::icons::spawn_icon_loader(requests, tx);
    }

    pub fn extension_summary(&self) -> Vec<ExtensionStat> {
        let mut acc: HashMap<String, ExtensionStat> = HashMap::new();
        let no_ext = self.i18n().no_extension().to_string();
        for item in &self.entries {
            if item.is_hidden && !self.show_hidden {
                continue;
            }
            if item.is_dir {
                if let Some(map) = self.ext_cache.get(&item.path) {
                    for (ext, st) in map {
                        let e = acc.entry(ext.clone()).or_insert_with(|| ExtensionStat {
                            extension: ext.clone(),
                            count: 0,
                            total_bytes: 0,
                        });
                        e.count += st.count;
                        e.total_bytes += st.total_bytes;
                    }
                }
            } else {
                let ext = if item.extension.is_empty() {
                    no_ext.clone()
                } else {
                    item.extension.clone()
                };
                let e = acc.entry(ext.clone()).or_insert_with(|| ExtensionStat {
                    extension: ext,
                    count: 0,
                    total_bytes: 0,
                });
                e.count += 1;
                e.total_bytes += item.size_bytes;
            }
        }
        let mut list: Vec<ExtensionStat> = acc.into_values().collect();
        list.sort_by_key(|s| std::cmp::Reverse(s.total_bytes));
        list
    }

    fn set_clipboard(&mut self, paths: Vec<PathBuf>, is_cut: bool) {
        if paths.is_empty() {
            return;
        }
        self.clipboard = Some(ClipboardState { paths, is_cut });
    }

    fn open_path(&mut self, path: &std::path::Path) {
        if let Err(err) = open::that(path) {
            self.error_message = Some(self.i18n().open_error(&err.to_string()));
        }
    }

    fn paste_clipboard(&mut self) {
        if self.copy_rx.is_some() {
            return;
        }
        let Some(clipboard) = self.clipboard.clone() else {
            return;
        };
        if clipboard.paths.is_empty() {
            return;
        }
        let dest = self.current_path.clone();
        let i18n = self.i18n();
        let is_cut = clipboard.is_cut;
        let paths = clipboard.paths.clone();
        let (tx, rx) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));

        self.copy_rx = Some(rx);
        self.copy_cancel = Some(cancel.clone());
        self.copy_is_cut = is_cut;
        self.copy_destination = Some(dest.clone());
        self.copy_progress = Some(ops::CopyProgress {
            index: 0,
            total: paths.len().max(1),
            name: String::new(),
            file_copied: 0,
            file_total: 0,
        });
        self.info_message = None;
        self.error_message = None;

        thread::spawn(move || {
            let mut last_emit = std::time::Instant::now();
            let result = ops::copy_or_move_items_with_progress(
                &paths,
                &dest,
                is_cut,
                &cancel,
                |progress| {
                    if last_emit.elapsed() >= std::time::Duration::from_millis(60) {
                        last_emit = std::time::Instant::now();
                        let _ = tx.send(CopyMessage::Progress(progress));
                    }
                },
                &i18n,
            );
            let _ = tx.send(CopyMessage::Done(result));
        });
    }

    fn cancel_copy(&mut self) {
        if let Some(flag) = &self.copy_cancel {
            flag.store(true, Ordering::Relaxed);
        }
    }

    fn confirm_modal(&mut self) {
        let Some(modal) = self.modal.take() else {
            return;
        };
        let i18n = self.i18n();
        match &modal.kind {
            ModalKind::NewFolder => {
                let parent = self.current_path.clone();
                match ops::create_folder(&parent, &modal.input, &i18n) {
                    Ok(_) => {
                        self.navigate_to(parent, false);
                        self.info_message = Some(i18n.new_folder_title().to_string());
                    }
                    Err(err) => {
                        self.error_message = Some(err);
                        self.modal = Some(modal);
                    }
                }
            }
            ModalKind::Rename(path) => match ops::rename_item(path, &modal.input, &i18n) {
                Ok(_) => {
                    let current = self.current_path.clone();
                    self.navigate_to(current, false);
                    self.info_message = Some(i18n.rename_title().to_string());
                }
                Err(err) => {
                    self.error_message = Some(err);
                    self.modal = Some(modal);
                }
            },
            ModalKind::Delete(paths) => {
                self.delete_items(paths.clone());
            }
        }
    }

    fn start_compress(&mut self, paths: Vec<PathBuf>) {
        if paths.is_empty() {
            return;
        }
        let dest = self.current_path.clone();
        let i18n = self.i18n();
        let (tx, rx) = mpsc::channel();
        self.zip_op_rx = Some(rx);
        thread::spawn(move || {
            let result = ops::create_zip_from_items(&paths, &dest, &i18n)
                .map(|p| ZipOpResult::Info(i18n.compressed_to(&p.to_string_lossy())))
                .unwrap_or_else(ZipOpResult::Error);
            let _ = tx.send(result);
        });
    }

    fn start_extract_all(&mut self, zip_path: PathBuf) {
        let dest = self.current_path.clone();
        let i18n = self.i18n();
        let (tx, rx) = mpsc::channel();
        self.zip_op_rx = Some(rx);
        thread::spawn(move || {
            let result = ops::extract_zip_all(&zip_path, &dest, &i18n)
                .map(|p| ZipOpResult::Info(i18n.extracted_to(&p.to_string_lossy())))
                .unwrap_or_else(ZipOpResult::Error);
            let _ = tx.send(result);
        });
    }

    fn start_extract_entry(&mut self, archive_path: PathBuf, entry_index: usize) {
        let dest = self.current_path.clone();
        let i18n = self.i18n();
        let (tx, rx) = mpsc::channel();
        self.zip_op_rx = Some(rx);
        thread::spawn(move || {
            let result = ops::extract_zip_entry(&archive_path, entry_index, &dest, &i18n)
                .map(|p| ZipOpResult::Info(i18n.extracted_to(&p.to_string_lossy())))
                .unwrap_or_else(ZipOpResult::Error);
            let _ = tx.send(result);
        });
    }

    fn start_open_zip_entry(&mut self, archive_path: PathBuf, entry_index: usize) {
        let i18n = self.i18n();
        let (tx, rx) = mpsc::channel();
        self.zip_op_rx = Some(rx);
        thread::spawn(move || {
            match ops::extract_zip_entry_to_temp(&archive_path, entry_index, &i18n) {
                Ok(path) => match open::that(&path) {
                    Ok(()) => {
                        let _ = tx.send(ZipOpResult::Info(
                            i18n.extracted_to(&path.to_string_lossy()),
                        ));
                    }
                    Err(err) => {
                        let _ = tx.send(ZipOpResult::Error(i18n.open_error(&err.to_string())));
                    }
                },
                Err(err) => {
                    let _ = tx.send(ZipOpResult::Error(err));
                }
            }
        });
    }

    fn delete_items(&mut self, paths: Vec<PathBuf>) {
        if paths.is_empty() {
            return;
        }
        let i18n = self.i18n();
        let mut first_error = None;
        for path in &paths {
            match fs::send_to_trash(path, &i18n) {
                Ok(()) => {
                    self.invalidate_ancestors(path);
                    self.global_results.retain(|i| &i.path != path);
                }
                Err(e) => {
                    if first_error.is_none() {
                        first_error = Some(e);
                    }
                }
            }
        }
        self.selected.clear();
        self.selection_anchor = None;
        let current = self.current_path.clone();
        self.navigate_to(current, false);
        if let Some(err) = first_error {
            self.error_message = Some(err);
        }
    }
}

fn format_operation_message(i18n: &I18n, count: usize, moved: bool) -> String {
    match i18n.lang {
        Language::Spanish => {
            if moved {
                format!("{} elementos movidos.", count)
            } else {
                format!("{} elementos copiados.", count)
            }
        }
        Language::English => {
            if moved {
                format!("{} items moved.", count)
            } else {
                format!("{} items copied.", count)
            }
        }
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
            sort_descending: true,
            search_scope: SearchScope::CurrentFolder,
            search_text: String::new(),
            extension_filter: None,
            show_hidden: false,
            show_right_panel: true,
            right_tab: RightTab::Preview,
            preview: PreviewContent::Empty,
            archive_filter: String::new(),
            clipboard: None,
            modal: None,
            info_message: None,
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
            zip_op_rx: None,
            copy_progress: None,
            copy_rx: None,
            copy_cancel: None,
            copy_is_cut: false,
            copy_destination: None,
            icon_cache: IconCache::default(),
            icon_tx: None,
            icon_rx: None,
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
        let visible: Vec<&str> = state
            .entries
            .iter()
            .filter(|i| state.matches_filters(i))
            .map(|i| i.name.as_str())
            .collect();
        assert_eq!(visible, vec!["big.zip"]);

        state.apply(
            Action::SetExtensionFilter(Some("(sin extensión)".to_string())),
            &ctx,
        );
        let no_ext_visible: Vec<&str> = state
            .entries
            .iter()
            .filter(|i| state.matches_filters(i))
            .map(|i| i.name.as_str())
            .collect();
        assert_eq!(no_ext_visible, vec!["README"]);

        state.apply(Action::SetExtensionFilter(None), &ctx);
        state.apply(Action::ChangeSearch(">1kb ext:zip".to_string()), &ctx);
        let query_visible: Vec<&str> = state
            .entries
            .iter()
            .filter(|i| state.matches_filters(i))
            .map(|i| i.name.as_str())
            .collect();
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

        // Default is size descending
        assert_eq!(state.entries[0].name, "b.txt");

        state.apply(Action::ChangeSort(SortMode::Name), &ctx);
        assert_eq!(state.entries[0].name, "a.rs");

        // Clicking the same column toggles direction
        state.apply(Action::ChangeSort(SortMode::Name), &ctx);
        assert_eq!(state.entries[0].name, "b.txt");

        state.apply(Action::ChangeSort(SortMode::Name), &ctx);
        assert_eq!(state.lang, Language::Spanish);
        state.apply(Action::ToggleLanguage, &ctx);
        assert_eq!(state.lang, Language::English);
        assert_eq!(
            state.entries[0].kind_label,
            I18n::new(Language::English).source_code("RS")
        );
    }

    #[test]
    fn test_archive_entry_open_and_close_flow() {
        let dir = tempdir().unwrap();
        let root = dir.path().to_path_buf();
        let zip_path = root.join("pack.zip");
        {
            let file = std::fs::File::create(&zip_path).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            zip.start_file("msg.txt", zip::write::SimpleFileOptions::default())
                .unwrap();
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
                Some(ArchiveEntryPreview::Text {
                    name,
                    content,
                    truncated,
                }) => {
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

    #[test]
    fn test_modal_create_folder_rename_and_delete() {
        let dir = tempdir().unwrap();
        let root = dir.path().to_path_buf();
        std::fs::write(root.join("file.txt"), b"x").unwrap();

        let ctx = egui::Context::default();
        let mut state = test_state(root.clone());

        state.apply(Action::PromptNewFolder, &ctx);
        state.apply(Action::UpdateModalInput("nueva".to_string()), &ctx);
        state.apply(Action::ConfirmModal, &ctx);
        assert!(root.join("nueva").is_dir());

        state.apply(Action::PromptRename(root.join("file.txt")), &ctx);
        state.apply(Action::UpdateModalInput("renombrado.txt".to_string()), &ctx);
        state.apply(Action::ConfirmModal, &ctx);
        assert!(!root.join("file.txt").exists());
        assert!(root.join("renombrado.txt").is_file());

        state.apply(
            Action::PromptDelete(vec![root.join("renombrado.txt")]),
            &ctx,
        );
        assert!(state.modal.is_some());
        state.apply(Action::ConfirmModal, &ctx);
        assert!(!root.join("renombrado.txt").exists());
    }

    #[test]
    fn test_clipboard_copy_and_move() {
        let dir = tempdir().unwrap();
        let root = dir.path().to_path_buf();
        let sub = root.join("sub");
        std::fs::create_dir(&sub).unwrap();
        std::fs::write(root.join("move.txt"), b"data").unwrap();

        let ctx = egui::Context::default();
        let mut state = test_state(root.clone());

        state.apply(Action::CutItems(vec![root.join("move.txt")]), &ctx);
        state.apply(Action::NavigateTo(sub.clone()), &ctx);
        state.apply(Action::PasteItems, &ctx);
        wait_for_copy(&mut state, &ctx);
        assert!(!root.join("move.txt").exists());
        assert!(sub.join("move.txt").is_file());

        state.apply(Action::NavigateTo(root.clone()), &ctx);
        state.apply(Action::CopyItems(vec![sub.join("move.txt")]), &ctx);
        state.apply(Action::PasteItems, &ctx);
        wait_for_copy(&mut state, &ctx);
        assert!(root.join("move.txt").is_file());
        assert!(sub.join("move.txt").is_file());
    }

    fn wait_for_copy(state: &mut AppState, ctx: &egui::Context) {
        for _ in 0..200 {
            state.poll_async(ctx);
            if !state.is_copying() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("copy operation did not finish in time");
    }

    #[derive(Default)]
    struct TestStorage(HashMap<String, String>);

    impl eframe::Storage for TestStorage {
        fn get_string(&self, key: &str) -> Option<String> {
            self.0.get(key).cloned()
        }

        fn set_string(&mut self, key: &str, value: String) {
            self.0.insert(key.to_string(), value);
        }

        fn flush(&mut self) {}
    }

    #[test]
    fn test_settings_roundtrip() {
        let dir = tempdir().unwrap();
        let root = dir.path().to_path_buf();
        let mut state = test_state(root.clone());
        state.lang = Language::English;
        state.sort_mode = SortMode::Name;
        state.sort_descending = false;
        state.show_hidden = true;
        state.show_right_panel = false;

        let mut storage = TestStorage::default();
        state.save_settings(&mut storage);
        let saved: SavedSettings = eframe::get_value(&storage, "explorer_settings").unwrap();

        assert_eq!(saved.lang, Language::English);
        assert_eq!(saved.sort_mode, SortMode::Name);
        assert!(!saved.sort_descending);
        assert!(saved.show_hidden);
        assert!(!saved.show_right_panel);
        assert_eq!(saved.current_path, root);

        let mut restored = test_state(root);
        restored.apply_saved(saved);
        assert_eq!(restored.lang, Language::English);
        assert_eq!(restored.sort_mode, SortMode::Name);
        assert!(!restored.sort_descending);
        assert!(restored.show_hidden);
        assert!(!restored.show_right_panel);
    }

    #[test]
    fn test_hidden_filter_and_keyboard_selection() {
        let dir = tempdir().unwrap();
        let root = dir.path().to_path_buf();
        std::fs::write(root.join("a.txt"), b"a").unwrap();
        std::fs::write(root.join("b.txt"), b"b").unwrap();
        std::fs::write(root.join(".hidden"), b"h").unwrap();

        let ctx = egui::Context::default();
        let mut state = test_state(root);
        assert!(state.visible_items().iter().all(|i| i.name != ".hidden"));

        state.apply(Action::ToggleHidden, &ctx);
        assert!(state.visible_items().iter().any(|i| i.name == ".hidden"));

        state.apply(Action::MoveSelection(1), &ctx);
        assert_eq!(state.selected.len(), 1);
    }
}
