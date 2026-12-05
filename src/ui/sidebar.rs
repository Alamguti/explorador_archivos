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

    let access: Vec<(&str, Option<PathBuf>)> = vec![
        (t.home(), std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from)),
        (t.desktop(), std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join("Desktop"))),
        (t.documents(), std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join("Documents"))),
        (t.downloads(), std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join("Downloads"))),
    ];

    for (name, path_opt) in access {
        if let Some(path) = path_opt {
            if ui.selectable_label(state.current_path == path, name).clicked() {
                actions.push(Action::NavigateDirect(path));
            }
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
