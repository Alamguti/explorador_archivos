pub mod file_list;
pub mod right_panel;
pub mod sidebar;
pub mod top_bar;

use eframe::egui;

use crate::action::Action;
use crate::state::{AppState, ModalKind};

pub struct ExplorerApp {
    pub state: AppState,
}

impl ExplorerApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            state: AppState::new(cc),
        }
    }
}

impl eframe::App for ExplorerApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.state.save_settings(storage);
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut actions: Vec<Action> = Vec::new();
        let modal_open = self.state.modal.is_some();
        let copying = self.state.is_copying();

        if copying && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            actions.push(Action::CancelCopy);
        } else if modal_open {
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                actions.push(Action::CancelModal);
            } else if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
                actions.push(Action::ConfirmModal);
            }
        } else {
            let (back, forward) = ctx.input(|i| {
                (
                    i.pointer.button_clicked(egui::PointerButton::Extra1)
                        || (i.modifiers.alt && i.key_pressed(egui::Key::ArrowLeft)),
                    i.pointer.button_clicked(egui::PointerButton::Extra2)
                        || (i.modifiers.alt && i.key_pressed(egui::Key::ArrowRight)),
                )
            });
            if back {
                actions.push(Action::GoBack);
            } else if forward {
                actions.push(Action::GoForward);
            }

            if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::F)) {
                actions.push(Action::FocusSearch);
            }
            if ctx.input(|i| i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(egui::Key::N)) {
                actions.push(Action::PromptNewFolder);
            }
            if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::H)) {
                actions.push(Action::ToggleHidden);
            }

            let typing = ctx.wants_keyboard_input();
            if !typing {
                let ctrl = ctx.input(|i| i.modifiers.ctrl);
                if ctrl && ctx.input(|i| i.key_pressed(egui::Key::A)) {
                    actions.push(Action::SelectAll);
                }
                if ctrl && ctx.input(|i| i.key_pressed(egui::Key::C)) {
                    actions.push(Action::CopySelected);
                }
                if ctrl && ctx.input(|i| i.key_pressed(egui::Key::X)) {
                    actions.push(Action::CutSelected);
                }
                if ctrl && ctx.input(|i| i.key_pressed(egui::Key::V)) {
                    actions.push(Action::PasteItems);
                }
                if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                    actions.push(Action::Escape);
                }
                if ctx.input(|i| i.key_pressed(egui::Key::Backspace)) {
                    actions.push(Action::GoUp);
                }
                if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                    actions.push(Action::MoveSelection(1));
                }
                if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                    actions.push(Action::MoveSelection(-1));
                }
                if ctx.input(|i| i.key_pressed(egui::Key::F2)) && self.state.selected.len() == 1 {
                    if let Some(path) = self.state.selected.iter().next().cloned() {
                        actions.push(Action::PromptRename(path));
                    }
                }
                if ctx.input(|i| i.key_pressed(egui::Key::Delete))
                    && !self.state.selected.is_empty()
                {
                    actions.push(Action::DeleteSelected);
                }
                if ctx.input(|i| i.key_pressed(egui::Key::Enter)) && self.state.selected.len() == 1
                {
                    if let Some(path) = self.state.selected.iter().next().cloned() {
                        if let Some(item) = self
                            .state
                            .visible_items()
                            .into_iter()
                            .find(|i| i.path == path)
                        {
                            actions.push(Action::OpenItem(item.clone()));
                        } else {
                            actions.push(Action::OpenPath(path));
                        }
                    }
                }
            }
        }

        self.state.poll_async(ctx);

        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            actions.extend(top_bar::draw(ui, &self.state));
        });
        if self.state.focus_search {
            self.state.focus_search = false;
        }

        egui::SidePanel::left("left_panel")
            .resizable(false)
            .exact_width(230.0)
            .show(ctx, |ui| {
                actions.extend(sidebar::draw(ui, &self.state));
            });

        if self.state.show_right_panel {
            let width = (ctx.screen_rect().width() * 0.33).clamp(280.0, 560.0);
            egui::SidePanel::right("right_panel")
                .resizable(true)
                .default_width(width)
                .min_width(240.0)
                .show(ctx, |ui| {
                    actions.extend(right_panel::draw(ui, &self.state));
                });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            actions.extend(file_list::draw(ui, &self.state));
        });

        self.state.request_visible_icons();

        actions.extend(draw_copy_progress(ctx, &self.state));
        actions.extend(draw_modal(ctx, &self.state));

        for action in actions {
            self.state.apply(action, ctx);
        }
    }
}

fn draw_copy_progress(ctx: &egui::Context, state: &AppState) -> Vec<Action> {
    let mut actions = Vec::new();
    let Some(progress) = &state.copy_progress else {
        return actions;
    };
    let t = state.i18n();

    egui::Window::new(if state.is_moving() {
        t.moving()
    } else {
        t.copying()
    })
    .collapsible(false)
    .resizable(false)
    .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
    .show(ctx, |ui| {
        let file_fraction = if progress.file_total > 0 {
            progress.file_copied as f32 / progress.file_total as f32
        } else {
            0.0
        };
        let overall = if progress.total > 0 {
            (progress.index as f32 + file_fraction) / progress.total as f32
        } else {
            0.0
        };
        ui.add(
            egui::ProgressBar::new(overall.clamp(0.0, 1.0))
                .desired_width(340.0)
                .show_percentage(),
        );
        if !progress.name.is_empty() {
            ui.label(t.copying_item(
                (progress.index + 1).min(progress.total),
                progress.total,
                &progress.name,
            ));
        }
        ui.add_space(6.0);
        if ui.button(t.cancel()).clicked() {
            actions.push(Action::CancelCopy);
        }
    });

    actions
}

fn draw_modal(ctx: &egui::Context, state: &AppState) -> Vec<Action> {
    let mut actions = Vec::new();
    let Some(modal) = &state.modal else {
        return actions;
    };
    let t = state.i18n();

    let title = match &modal.kind {
        ModalKind::NewFolder => t.new_folder_title(),
        ModalKind::Rename(_) => t.rename_title(),
        ModalKind::Delete(_) => t.confirm_delete_title(),
    };

    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ctx, |ui| match &modal.kind {
            ModalKind::NewFolder | ModalKind::Rename(_) => {
                let mut input = modal.input.clone();
                let response = ui.add(
                    egui::TextEdit::singleline(&mut input)
                        .desired_width(300.0)
                        .hint_text(t.new_folder_title()),
                );
                if !response.has_focus() {
                    response.request_focus();
                }
                if response.changed() {
                    actions.push(Action::UpdateModalInput(input.clone()));
                }
                ui.add_space(8.0);
                let primary = match &modal.kind {
                    ModalKind::NewFolder => t.create(),
                    _ => t.confirm(),
                };
                ui.horizontal(|ui| {
                    if ui.button(primary).clicked() {
                        actions.push(Action::ConfirmModal);
                    }
                    if ui.button(t.cancel()).clicked() {
                        actions.push(Action::CancelModal);
                    }
                });
            }
            ModalKind::Delete(paths) => {
                let first = paths
                    .iter()
                    .next()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().to_string());
                ui.label(t.confirm_delete_msg(paths.len(), first.as_deref()));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(t.confirm()).clicked() {
                        actions.push(Action::ConfirmModal);
                    }
                    if ui.button(t.cancel()).clicked() {
                        actions.push(Action::CancelModal);
                    }
                });
            }
        });

    actions
}
