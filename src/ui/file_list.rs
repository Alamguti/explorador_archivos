use eframe::egui;

use crate::action::Action;
use crate::fs::{format_size, FileItem};
use crate::state::{AppState, SearchScope, SortMode};

fn extension_color(ext: &str) -> egui::Color32 {
    match ext {
        "mp4" | "mkv" | "avi" | "mov" | "webm" | "mp3" | "wav" | "flac" => egui::Color32::from_rgb(165, 95, 225),
        "zip" | "rar" | "7z" | "tar" | "gz" => egui::Color32::from_rgb(225, 120, 50),
        "exe" | "msi" | "bat" | "cmd" => egui::Color32::from_rgb(70, 185, 110),
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp" => egui::Color32::from_rgb(65, 175, 215),
        "pdf" => egui::Color32::from_rgb(215, 65, 65),
        "rs" | "py" | "js" | "ts" | "php" | "json" | "html" | "css" => egui::Color32::from_rgb(95, 155, 235),
        _ => egui::Color32::from_gray(155),
    }
}

fn draw_icon(ui: &mut egui::Ui, item: &FileItem) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
    if !ui.is_rect_visible(rect) { return; }
    let p = ui.painter();
    if item.is_dir {
        let tab = egui::Rect::from_min_max(egui::pos2(rect.min.x + 1.0, rect.min.y + 2.0), egui::pos2(rect.min.x + 8.5, rect.min.y + 5.5));
        p.rect_filled(tab, 1.5, egui::Color32::from_rgb(225, 175, 45));
        let body = egui::Rect::from_min_max(egui::pos2(rect.min.x + 1.0, rect.min.y + 4.5), egui::pos2(rect.max.x - 1.0, rect.max.y - 2.0));
        p.rect_filled(body, 2.0, egui::Color32::from_rgb(250, 200, 65));
    } else {
        let accent = extension_color(&item.extension);
        let sheet = egui::Rect::from_min_max(egui::pos2(rect.min.x + 3.0, rect.min.y + 1.5), egui::pos2(rect.max.x - 3.0, rect.max.y - 1.5));
        p.rect_filled(sheet, 1.5, egui::Color32::from_rgb(235, 238, 242));
        let stripe = egui::Rect::from_min_max(egui::pos2(sheet.min.x, sheet.max.y - 4.5), egui::pos2(sheet.max.x, sheet.max.y));
        p.rect_filled(stripe, 1.0, accent);
    }
}

pub fn draw(ui: &mut egui::Ui, state: &AppState) -> Vec<Action> {
    let mut actions = Vec::new();
    let t = state.i18n();

    if let Some(err) = &state.error_message {
        ui.colored_label(egui::Color32::LIGHT_RED, err);
        ui.separator();
    }

    let has_filters = state.extension_filter.is_some() || !state.search_text.trim().is_empty();
    if has_filters {
        egui::Frame::none().fill(egui::Color32::from_rgb(45, 55, 72)).inner_margin(egui::Margin::symmetric(8.0, 4.0)).rounding(4.0).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.colored_label(egui::Color32::from_rgb(250, 200, 65), t.active_filters());
                if let Some(ref ext) = state.extension_filter { ui.label(t.extension_filter(ext)); }
                if !state.search_text.trim().is_empty() {
                    let scope = match state.search_scope {
                        SearchScope::CurrentFolder => t.this_folder(),
                        SearchScope::Subfolders => t.subfolders(),
                        SearchScope::WholeDisk => t.whole_disk(),
                    };
                    ui.label(t.search_filter(scope, state.search_text.trim()));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button(t.clear_all()).clicked() { actions.push(Action::ClearFilters); }
                });
            });
        });
        ui.add_space(4.0);
    }

    ui.horizontal(|ui| {
        ui.add_space(24.0);
        let name_h = if state.sort_mode == SortMode::Name { format!("{} ▼", t.col_name()) } else { t.col_name().to_string() };
        if ui.selectable_label(state.sort_mode == SortMode::Name, egui::RichText::new(name_h).strong()).clicked() {
            actions.push(Action::ChangeSort(SortMode::Name));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let size_h = if state.sort_mode == SortMode::SizeDesc { format!("{} ▼", t.col_size()) } else { t.col_size().to_string() };
            if ui.add_sized([85.0, 18.0], egui::SelectableLabel::new(state.sort_mode == SortMode::SizeDesc, egui::RichText::new(size_h).strong())).clicked() {
                actions.push(Action::ChangeSort(SortMode::SizeDesc));
            }
            ui.add_sized([125.0, 18.0], egui::Label::new(egui::RichText::new(t.col_percent()).strong()));
            let type_h = if state.sort_mode == SortMode::Kind { format!("{} ▼", t.col_type()) } else { t.col_type().to_string() };
            if ui.add_sized([155.0, 18.0], egui::SelectableLabel::new(state.sort_mode == SortMode::Kind, egui::RichText::new(type_h).strong())).clicked() {
                actions.push(Action::ChangeSort(SortMode::Kind));
            }
        });
    });
    ui.separator();

    let global = state.is_global_search_mode();
    let list = if global { &state.global_results } else { &state.entries };
    let total_ref: u64 = list.iter().map(|i| i.size_bytes).sum();
    let mut footer_count = 0usize;
    let mut footer_bytes = 0u64;

    egui::ScrollArea::vertical().id_salt("scroll_central").show(ui, |ui| {
        for item in list {
            if !state.matches_filters(item) { continue; }
            footer_count += 1;
            footer_bytes += item.size_bytes;
            let selected = state.selected.contains(&item.path);
            let pct = if total_ref > 0 { item.size_bytes as f32 / total_ref as f32 } else { 0.0 };

            ui.horizontal(|ui| {
                draw_icon(ui, item);
                let name_text = if item.is_dir {
                    egui::RichText::new(&item.name).color(egui::Color32::from_gray(245))
                } else {
                    egui::RichText::new(&item.name).color(egui::Color32::from_gray(205))
                };
                let resp = ui.selectable_label(selected, name_text);
                if !item.relative_path.is_empty() { ui.weak(format!("({})", item.relative_path)); }

                if resp.clicked() {
                    let mods = ui.input(|i| i.modifiers);
                    actions.push(Action::ClickItem { item: item.clone(), ctrl: mods.ctrl, shift: mods.shift });
                }
                if resp.double_clicked() { actions.push(Action::OpenItem(item.clone())); }

                resp.context_menu(|ui| {
                    if let Some(parent) = item.path.parent() {
                        if ui.button(t.open_location()).clicked() {
                            actions.push(Action::OpenLocation(parent.to_path_buf()));
                            ui.close_menu();
                        }
                    }
                    let del_label = if selected && state.selected.len() > 1 { t.delete_n_to_trash(state.selected.len()) } else { t.delete_to_trash().to_string() };
                    if ui.button(del_label).clicked() {
                        if selected && state.selected.len() > 1 {
                            actions.push(Action::DeleteItems(state.selected.iter().cloned().collect()));
                        } else {
                            actions.push(Action::DeleteItems(vec![item.path.clone()]));
                        }
                        ui.close_menu();
                    }
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_sized([85.0, 18.0], egui::Label::new(format_size(item.size_bytes)));
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(125.0, 16.0), egui::Sense::hover());
                    if ui.is_rect_visible(rect) {
                        let p = ui.painter();
                        p.rect_filled(rect, 2.0, egui::Color32::from_gray(40));
                        let mut fill = rect;
                        fill.set_width(rect.width() * pct.clamp(0.0, 1.0));
                        let color = if item.is_dir { egui::Color32::from_rgb(45, 115, 195) } else { extension_color(&item.extension) };
                        p.rect_filled(fill, 2.0, color);
                        p.text(rect.center(), egui::Align2::CENTER_CENTER, format!("{:.1}%", pct * 100.0), egui::FontId::proportional(11.0), egui::Color32::WHITE);
                    }
                    ui.add_sized([155.0, 18.0], egui::Label::new(egui::RichText::new(&item.kind_label).color(egui::Color32::from_gray(150)).size(12.0)));
                });
            });
        }
    });

    ui.separator();
    ui.horizontal(|ui| {
        ui.label(t.showing_items(footer_count, &format_size(footer_bytes), state.selected.len()));
        if state.calculating || state.searching {
            ui.separator(); ui.spinner();
            let msg = if state.searching { t.searching_disk() } else { t.analyzing_tree() };
            ui.colored_label(egui::Color32::from_rgb(100, 180, 255), msg);
        }
        if let Some(disk) = state.current_disk() {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let used = disk.total_bytes.saturating_sub(disk.available_bytes);
                let ratio = if disk.total_bytes > 0 { used as f32 / disk.total_bytes as f32 } else { 0.0 };
                let bar = egui::ProgressBar::new(ratio).desired_width(160.0).text(t.free_of(&format_size(disk.available_bytes), &format_size(disk.total_bytes)));
                ui.add(bar);
                ui.strong(t.drive(&disk.mount_point.to_string_lossy()));
            });
        }
    });

    actions
}
