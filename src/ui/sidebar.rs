use eframe::egui;
use std::path::PathBuf;

use crate::action::Action;
use crate::fs::format_size;
use crate::state::AppState;

pub fn draw(ui: &mut egui::Ui, state: &AppState) -> Vec<Action> {
    let mut actions = Vec::new();
    let t = state.i18n();

    ui.heading(t.quick_access());
    ui.separator();

    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from);
    let onedrive = std::env::var_os("OneDrive")
        .or_else(|| std::env::var_os("OneDriveConsumer"))
        .map(PathBuf::from);

    let mut access: Vec<(&str, PathBuf)> = Vec::new();
    if let Some(home) = &home {
        access.push((t.home(), home.clone()));
    }
    let mut push_known = |label: &'static str, folder: &str| {
        if let Some(home) = &home {
            let path = home.join(folder);
            if path.is_dir() {
                access.push((label, path));
            }
        }
    };
    push_known(t.desktop(), "Desktop");
    push_known(t.documents(), "Documents");
    push_known(t.downloads(), "Downloads");
    if let Some(path) = onedrive {
        if path.is_dir() {
            access.push(("☁ OneDrive", path));
        }
    }

    for (name, path) in access {
        if ui.selectable_label(state.current_path == path, name).clicked() {
            actions.push(Action::NavigateDirect(path));
        }
    }

    ui.add_space(10.0);
    ui.separator();
    ui.heading(t.disks());
    ui.separator();

    for disk in &state.disks {
        let total = disk.total_bytes as f32;
        let used = disk.total_bytes.saturating_sub(disk.available_bytes);
        let ratio = if total > 0.0 { (used as f32) / total } else { 0.0 };
        let mount = disk.mount_point.to_string_lossy().to_string();
        let label = t.local_disk(mount.trim_end_matches('\\'));
        if ui.selectable_label(state.current_path.starts_with(&disk.mount_point), label).clicked() {
            actions.push(Action::NavigateDirect(disk.mount_point.clone()));
        }
        ui.add(egui::ProgressBar::new(ratio).desired_width(ui.available_width()).text(
            t.free_of(&format_size(disk.available_bytes), &format_size(disk.total_bytes))
        ));
        ui.add_space(6.0);
    }

    ui.add_space(10.0);
    ui.separator();
    ui.weak(t.search_hint());

    actions
}
