pub mod file_list;
pub mod right_panel;
pub mod sidebar;
pub mod top_bar;

use eframe::egui;

use crate::action::Action;
use crate::state::AppState;

pub struct ExplorerApp {
    pub state: AppState,
}

impl Default for ExplorerApp {
    fn default() -> Self {
        Self { state: AppState::default() }
    }
}

impl eframe::App for ExplorerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut actions: Vec<Action> = Vec::new();

        let (back, forward) = ctx.input(|i| {
            (
                i.pointer.button_clicked(egui::PointerButton::Extra1) || (i.modifiers.alt && i.key_pressed(egui::Key::ArrowLeft)),
                i.pointer.button_clicked(egui::PointerButton::Extra2) || (i.modifiers.alt && i.key_pressed(egui::Key::ArrowRight)),
            )
        });
        if back { actions.push(Action::GoBack); }
        else if forward { actions.push(Action::GoForward); }

        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::F)) {
            actions.push(Action::FocusSearch);
        }

        let typing = ctx.wants_keyboard_input();
        if !typing {
            if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::A)) { actions.push(Action::SelectAll); }
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { actions.push(Action::Escape); }
            if ctx.input(|i| i.key_pressed(egui::Key::Backspace)) { actions.push(Action::GoUp); }
            if ctx.input(|i| i.key_pressed(egui::Key::Delete)) && !self.state.selected.is_empty() { actions.push(Action::DeleteSelected); }
            if ctx.input(|i| i.key_pressed(egui::Key::Enter)) && self.state.selected.len() == 1 {
                if let Some(path) = self.state.selected.iter().next().cloned() {
                    if path.is_dir() { actions.push(Action::NavigateTo(path)); }
                    else { let _ = open::that(&path); }
                }
            }
        }

        self.state.poll_async(ctx);

        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            actions.extend(top_bar::draw(ui, &self.state));
        });
        if self.state.focus_search { self.state.focus_search = false; }

        egui::SidePanel::left("left_panel").resizable(false).exact_width(230.0).show(ctx, |ui| {
            actions.extend(sidebar::draw(ui, &self.state));
        });

        if self.state.show_right_panel {
            let width = (ctx.screen_rect().width() * 0.33).clamp(280.0, 560.0);
            egui::SidePanel::right("right_panel").resizable(true).default_width(width).min_width(240.0).show(ctx, |ui| {
                actions.extend(right_panel::draw(ui, &self.state));
            });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            actions.extend(file_list::draw(ui, &self.state));
        });

        for action in actions {
            self.state.apply(action, ctx);
        }
    }
}
