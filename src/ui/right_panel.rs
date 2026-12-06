use eframe::egui;

use crate::action::Action;
use crate::fs::format_size;
use crate::state::{AppState, ArchiveEntryPreview, PreviewContent, RightTab};

fn extension_color(ext: &str) -> egui::Color32 {
    match ext {
        "mp4" | "mkv" | "avi" | "mov" | "webm" | "mp3" | "wav" | "flac" => {
            egui::Color32::from_rgb(165, 95, 225)
        }
        "zip" | "rar" | "7z" | "tar" | "gz" => egui::Color32::from_rgb(225, 120, 50),
        "exe" | "msi" | "bat" | "cmd" => egui::Color32::from_rgb(70, 185, 110),
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp" => {
            egui::Color32::from_rgb(65, 175, 215)
        }
        "pdf" => egui::Color32::from_rgb(215, 65, 65),
        "rs" | "py" | "js" | "ts" | "php" | "json" | "html" | "css" => {
            egui::Color32::from_rgb(95, 155, 235)
        }
        _ => egui::Color32::from_gray(155),
    }
}

fn draw_image(
    ui: &mut egui::Ui,
    texture: &egui::TextureHandle,
    width: u32,
    height: u32,
    size_bytes: u64,
) {
    ui.weak(format!(
        "{} × {} px  |  {}",
        width,
        height,
        format_size(size_bytes)
    ));
    ui.separator();
    let avail_w = ui.available_width().max(60.0);
    let aspect = height as f32 / width.max(1) as f32;
    let h = (avail_w * aspect).min(480.0);
    let w = h / aspect.max(0.01);
    ui.image(egui::load::SizedTexture::new(
        texture.id(),
        egui::vec2(w, h),
    ));
}

fn draw_archive_entry(ui: &mut egui::Ui, entry: &ArchiveEntryPreview, t: crate::i18n::I18n) {
    match entry {
        ArchiveEntryPreview::Loading { name } => {
            ui.strong(name);
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(t.loading_preview());
            });
        }
        ArchiveEntryPreview::Text {
            name,
            content,
            truncated,
        } => {
            ui.strong(name);
            if *truncated {
                ui.weak(t.first_64kb());
            }
            ui.separator();
            ui.add(egui::Label::new(egui::RichText::new(content).monospace().size(11.5)).wrap());
        }
        ArchiveEntryPreview::Image {
            name,
            size_bytes,
            width,
            height,
            texture,
        } => {
            ui.strong(name);
            draw_image(ui, texture, *width, *height, *size_bytes);
        }
        ArchiveEntryPreview::Binary {
            name,
            size_bytes,
            hex_header,
        } => {
            ui.strong(name);
            ui.label(t.binary_file(&format_size(*size_bytes)));
            ui.separator();
            ui.weak(t.hex_header());
            ui.add(egui::Label::new(egui::RichText::new(hex_header).monospace().size(10.5)).wrap());
        }
        ArchiveEntryPreview::Error { name, message } => {
            ui.strong(name);
            ui.colored_label(egui::Color32::LIGHT_RED, message);
        }
    }
}

fn draw_archive(
    ui: &mut egui::Ui,
    archive: &crate::state::ArchivePreview,
    t: crate::i18n::I18n,
    archive_filter: &str,
    actions: &mut Vec<Action>,
) {
    ui.horizontal(|ui| {
        ui.strong(format!("🗜 {}", archive.name));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(t.extract_all()).clicked() {
                actions.push(Action::ExtractZipAll(archive.path.clone()));
            }
        });
    });
    ui.weak(format!(
        "{}  |  {}",
        format_size(archive.size_bytes),
        t.archive_items(archive.entries.len())
    ));
    ui.separator();

    if let Some(selected) = &archive.selected {
        if ui.button(t.archive_back()).clicked() {
            actions.push(Action::CloseArchiveEntry);
        }
        let selected_name = match selected {
            ArchiveEntryPreview::Loading { name } => name.as_str(),
            ArchiveEntryPreview::Text { name, .. } => name.as_str(),
            ArchiveEntryPreview::Image { name, .. } => name.as_str(),
            ArchiveEntryPreview::Binary { name, .. } => name.as_str(),
            ArchiveEntryPreview::Error { name, .. } => name.as_str(),
        };
        if let Some(index) = archive.entries.iter().position(|e| e.name == selected_name) {
            ui.horizontal(|ui| {
                if ui.button(t.extract_file()).clicked() {
                    actions.push(Action::ExtractZipEntry {
                        archive_path: archive.path.clone(),
                        entry_index: index,
                    });
                }
                if ui.button(t.open_external()).clicked() {
                    actions.push(Action::OpenZipEntryExternal {
                        archive_path: archive.path.clone(),
                        entry_index: index,
                    });
                }
            });
        }
        ui.add_space(2.0);
        draw_archive_entry(ui, selected, t);
        return;
    }

    if archive.entries.is_empty() {
        ui.weak(t.archive_empty());
        return;
    }

    if archive.truncated {
        ui.weak(t.archive_truncated(archive.entries.len()));
    }

    let mut filter_text = archive_filter.to_string();
    let filter_resp = ui.add(
        egui::TextEdit::singleline(&mut filter_text)
            .hint_text(t.archive_filter_hint())
            .desired_width(f32::INFINITY),
    );
    if filter_resp.changed() {
        actions.push(Action::UpdateArchiveFilter(filter_text));
    }

    let needle = archive_filter.trim().to_lowercase();
    let filtered: Vec<(usize, &crate::fs::preview_loader::ArchiveEntryInfo)> = archive
        .entries
        .iter()
        .enumerate()
        .filter(|(_, e)| needle.is_empty() || e.name.to_lowercase().contains(&needle))
        .collect();

    ui.weak(t.archive_open_hint());
    ui.add_space(4.0);

    if filtered.is_empty() {
        ui.weak(t.archive_empty());
        return;
    }

    let row_height = 21.0;
    egui::ScrollArea::vertical()
        .id_salt("scroll_archive")
        .show_rows(ui, row_height, filtered.len(), |ui, range| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for row in range {
                let (index, entry) = filtered[row];
                let icon = if entry.is_dir { "📁" } else { "📄" };
                let label = format!("{} {}", icon, entry.name);
                let mut clicked = false;

                ui.horizontal(|ui| {
                    let response = ui.selectable_label(false, label);
                    clicked = response.clicked();
                    response.clone().on_hover_text(t.archive_entry_sizes(
                        &format_size(entry.size_bytes),
                        &format_size(entry.compressed_bytes),
                    ));
                    response.context_menu(|ui| {
                        if ui.button(t.extract_file()).clicked() {
                            actions.push(Action::ExtractZipEntry {
                                archive_path: archive.path.clone(),
                                entry_index: index,
                            });
                            ui.close_menu();
                        }
                        if ui.button(t.open_external()).clicked() {
                            actions.push(Action::OpenZipEntryExternal {
                                archive_path: archive.path.clone(),
                                entry_index: index,
                            });
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button(t.extract_all()).clicked() {
                            actions.push(Action::ExtractZipAll(archive.path.clone()));
                            ui.close_menu();
                        }
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.weak(format_size(entry.size_bytes));
                    });
                });

                if clicked && !entry.is_dir {
                    actions.push(Action::OpenArchiveEntry {
                        archive_path: archive.path.clone(),
                        entry_index: index,
                        entry_name: entry.name.clone(),
                    });
                }
            }
        });
}

pub fn draw(ui: &mut egui::Ui, state: &AppState) -> Vec<Action> {
    let mut actions = Vec::new();
    let t = state.i18n();

    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if ui
            .selectable_label(state.right_tab == RightTab::Preview, t.preview())
            .clicked()
        {
            actions.push(Action::ChangeRightTab(RightTab::Preview));
        }
        if ui
            .selectable_label(state.right_tab == RightTab::Extensions, t.extensions())
            .clicked()
        {
            actions.push(Action::ChangeRightTab(RightTab::Extensions));
        }
    });
    ui.separator();

    match state.right_tab {
        RightTab::Preview => {
            egui::ScrollArea::vertical()
                .id_salt("scroll_preview")
                .show(ui, |ui| match &state.preview {
                    PreviewContent::Empty => {
                        ui.weak(t.preview_hint());
                    }
                    PreviewContent::Loading => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(t.loading_preview());
                        });
                    }
                    PreviewContent::Image {
                        name,
                        size_bytes,
                        width,
                        height,
                        texture,
                    } => {
                        ui.strong(name);
                        ui.weak(format!(
                            "{} × {} px  |  {}",
                            width,
                            height,
                            format_size(*size_bytes)
                        ));
                        ui.separator();
                        let avail_w = ui.available_width().max(60.0);
                        let aspect = *height as f32 / (*width).max(1) as f32;
                        let h = (avail_w * aspect).min(480.0);
                        let w = h / aspect.max(0.01);
                        ui.image(egui::load::SizedTexture::new(
                            texture.id(),
                            egui::vec2(w, h),
                        ));
                    }
                    PreviewContent::Text {
                        name,
                        content,
                        truncated,
                    } => {
                        ui.strong(name);
                        if *truncated {
                            ui.weak(t.first_64kb());
                        }
                        ui.separator();
                        ui.add(
                            egui::Label::new(egui::RichText::new(content).monospace().size(11.5))
                                .wrap(),
                        );
                    }
                    PreviewContent::Folder {
                        name,
                        total_bytes,
                        type_count,
                    } => {
                        ui.strong(format!("📁 {}", name));
                        ui.separator();
                        ui.label(t.total_size(&format_size(*total_bytes)));
                        ui.label(t.distinct_types(*type_count));
                    }
                    PreviewContent::Binary {
                        name,
                        size_bytes,
                        hex_header,
                    } => {
                        ui.strong(name);
                        ui.label(t.binary_file(&format_size(*size_bytes)));
                        ui.separator();
                        ui.weak(t.hex_header());
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(hex_header).monospace().size(10.5),
                            )
                            .wrap(),
                        );
                    }
                    PreviewContent::Archive(archive) => {
                        draw_archive(ui, archive, t, &state.archive_filter, &mut actions)
                    }
                    PreviewContent::Error(err) => {
                        ui.colored_label(egui::Color32::LIGHT_RED, err);
                    }
                });
        }
        RightTab::Extensions => {
            if state.extension_filter.is_some() {
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button(t.remove_filter()).clicked() {
                            actions.push(Action::SetExtensionFilter(None));
                        }
                    });
                });
            }
            let summary = state.extension_summary();
            let total: u64 = summary.iter().map(|s| s.total_bytes).sum();
            if summary.is_empty() {
                ui.weak(t.no_files_analyzed());
            } else {
                egui::ScrollArea::vertical()
                    .id_salt("scroll_summary")
                    .show(ui, |ui| {
                        for stat in summary {
                            let pct = if total > 0 {
                                stat.total_bytes as f32 / total as f32
                            } else {
                                0.0
                            };
                            let is_filtered =
                                state.extension_filter.as_ref() == Some(&stat.extension);
                            let color = extension_color(&stat.extension);
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    let (dot, _) = ui.allocate_exact_size(
                                        egui::vec2(10.0, 10.0),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().circle_filled(dot.center(), 4.5, color);
                                    let label = if stat.extension == "(sin extensión)"
                                        || stat.extension == "(no extension)"
                                    {
                                        t.no_extension().to_string()
                                    } else {
                                        format!(".{}", stat.extension)
                                    };
                                    let resp = ui.selectable_label(
                                        is_filtered,
                                        egui::RichText::new(label).strong(),
                                    );
                                    if resp.clicked() {
                                        if is_filtered {
                                            actions.push(Action::SetExtensionFilter(None));
                                        } else {
                                            actions.push(Action::SetExtensionFilter(Some(
                                                stat.extension.clone(),
                                            )));
                                        }
                                    }
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(format_size(stat.total_bytes));
                                        },
                                    );
                                });
                                ui.horizontal(|ui| {
                                    ui.weak(t.files_count(stat.count, pct * 100.0));
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            let (bar_rect, _) = ui.allocate_exact_size(
                                                egui::vec2(95.0, 6.0),
                                                egui::Sense::hover(),
                                            );
                                            let p = ui.painter();
                                            p.rect_filled(
                                                bar_rect,
                                                2.0,
                                                egui::Color32::from_gray(45),
                                            );
                                            let mut fill = bar_rect;
                                            fill.set_width(bar_rect.width() * pct.clamp(0.0, 1.0));
                                            p.rect_filled(fill, 2.0, color);
                                        },
                                    );
                                });
                                ui.add_space(4.0);
                            });
                        }
                    });
            }
        }
    }

    actions
}
