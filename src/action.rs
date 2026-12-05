use std::path::PathBuf;

use crate::fs::FileItem;
use crate::state::{SearchScope, SortMode, RightTab};

#[derive(Clone, Debug)]
pub enum Action {
    NavigateTo(PathBuf),
    NavigateDirect(PathBuf),
    GoBack,
    GoForward,
    GoUp,
    ChangeSort(SortMode),
    ClickItem { item: FileItem, ctrl: bool, shift: bool },
    OpenItem(FileItem),
    OpenArchiveEntry { archive_path: PathBuf, entry_index: usize, entry_name: String },
    CloseArchiveEntry,
    OpenLocation(PathBuf),
    DeleteItems(Vec<PathBuf>),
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
