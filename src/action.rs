use std::path::PathBuf;

use crate::fs::FileItem;
use crate::state::{RightTab, SearchScope, SortMode};

#[derive(Clone, Debug)]
pub enum Action {
    #[allow(dead_code)]
    NavigateTo(PathBuf),
    NavigateDirect(PathBuf),
    GoBack,
    GoForward,
    GoUp,
    ChangeSort(SortMode),
    ClickItem {
        item: FileItem,
        ctrl: bool,
        shift: bool,
    },
    OpenItem(FileItem),
    OpenPath(PathBuf),
    OpenArchiveEntry {
        archive_path: PathBuf,
        entry_index: usize,
        entry_name: String,
    },
    CloseArchiveEntry,
    OpenLocation(PathBuf),
    MoveSelection(i32),
    ToggleHidden,
    CopySelected,
    CutSelected,
    CopyItems(Vec<PathBuf>),
    CutItems(Vec<PathBuf>),
    PasteItems,
    CancelCopy,
    CopyPath(PathBuf),
    PromptNewFolder,
    PromptRename(PathBuf),
    PromptDelete(Vec<PathBuf>),
    UpdateModalInput(String),
    ConfirmModal,
    CancelModal,
    CompressToZip(Vec<PathBuf>),
    ExtractZipAll(PathBuf),
    ExtractZipEntry {
        archive_path: PathBuf,
        entry_index: usize,
    },
    OpenZipEntryExternal {
        archive_path: PathBuf,
        entry_index: usize,
    },
    UpdateArchiveFilter(String),
    SetExtensionFilter(Option<String>),
    ClearFilters,
    ChangeSearch(String),
    ChangeSearchScope(SearchScope),
    ForceRecalc,
    ToggleRightPanel,
    ChangeRightTab(RightTab),
    UpdatePathText(String),
    ConfirmPathText,
    SelectAll,
    Escape,
    DeleteSelected,
    FocusSearch,
    ToggleLanguage,
}
