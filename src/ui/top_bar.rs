use eframe::egui;

use crate::action::Action;
use crate::state::{AppState, SearchScope, SortMode};

fn sort_suffix(state: &AppState, mode: SortMode) -> &'static str {
    if state.sort_mode == mode {
        if state.sort_descending {
            " ▼"
        } else {
            " ▲"
        }
    } else {
        ""
    }
}

pub fn draw(ui: &mut egui::Ui, state: &AppState) -> Vec<Action> {
    let mut actions = Vec::new();
    let t = state.i18n();

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui
            .add_enabled(!state.back_stack.is_empty(), egui::Button::new("⬅"))
            .on_hover_text(t.back())
            .clicked()
        {
            actions.push(Action::GoBack);
        }
        if ui
            .add_enabled(!state.forward_stack.is_empty(), egui::Button::new("➡"))
            .on_hover_text(t.forward())
            .clicked()
        {
            actions.push(Action::GoForward);
        }
        if ui.button("⬆").on_hover_text(t.up()).clicked() {
            actions.push(Action::GoUp);
        }
        if ui.button(t.refresh()).clicked() {
            actions.push(Action::ForceRecalc);
        }
        if ui.button(t.new_folder()).clicked() {
            actions.push(Action::PromptNewFolder);
        }
        if let Some(clipboard) = &state.clipboard {
            let label = t.paste_n(clipboard.paths.len());
            if ui.button(label).clicked() {
                actions.push(Action::PasteItems);
            }
        }
        ui.separator();

        let name_label = format!("{}{}", t.name(), sort_suffix(state, SortMode::Name));
        if ui
            .selectable_label(state.sort_mode == SortMode::Name, name_label)
            .clicked()
        {
            actions.push(Action::ChangeSort(SortMode::Name));
        }
        let size_label = format!("{}{}", t.size(), sort_suffix(state, SortMode::SizeDesc));
        if ui
            .selectable_label(state.sort_mode == SortMode::SizeDesc, size_label)
            .clicked()
        {
            actions.push(Action::ChangeSort(SortMode::SizeDesc));
        }
        let type_label = format!("{}{}", t.type_label(), sort_suffix(state, SortMode::Kind));
        if ui
            .selectable_label(state.sort_mode == SortMode::Kind, type_label)
            .clicked()
        {
            actions.push(Action::ChangeSort(SortMode::Kind));
        }
        let date_label = format!("{}{}", t.modified(), sort_suffix(state, SortMode::Modified));
        if ui
            .selectable_label(state.sort_mode == SortMode::Modified, date_label)
            .clicked()
        {
            actions.push(Action::ChangeSort(SortMode::Modified));
        }

        ui.separator();
        let mut show = state.show_right_panel;
        if ui.toggle_value(&mut show, t.right_panel()).changed() {
            actions.push(Action::ToggleRightPanel);
        }
        let mut hidden = state.show_hidden;
        if ui
            .toggle_value(&mut hidden, t.show_hidden())
            .on_hover_text("Ctrl+H")
            .changed()
        {
            actions.push(Action::ToggleHidden);
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .button(state.lang.label())
                .on_hover_text("ES / EN")
                .clicked()
            {
                actions.push(Action::ToggleLanguage);
            }
        });
    });

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(t.path());
        let search_controls_width = 435.0;
        let path_width = (ui.available_width() - search_controls_width).max(120.0);

        let mut path_text = state.path_text.clone();
        let path_resp =
            ui.add(egui::TextEdit::singleline(&mut path_text).desired_width(path_width));
        if path_resp.changed() {
            actions.push(Action::UpdatePathText(path_text));
        }
        if path_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            actions.push(Action::ConfirmPathText);
        }

        let mut scope = state.search_scope;
        let prev = scope;
        egui::ComboBox::from_id_salt("search_scope")
            .selected_text(match scope {
                SearchScope::CurrentFolder => t.this_folder(),
                SearchScope::Subfolders => t.subfolders(),
                SearchScope::WholeDisk => t.whole_disk(),
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut scope, SearchScope::CurrentFolder, t.this_folder());
                ui.selectable_value(&mut scope, SearchScope::Subfolders, t.subfolders());
                ui.selectable_value(&mut scope, SearchScope::WholeDisk, t.whole_disk());
            });
        if scope != prev {
            actions.push(Action::ChangeSearchScope(scope));
        }

        let mut search = state.search_text.clone();
        let placeholder = match state.search_scope {
            SearchScope::CurrentFolder => t.search_placeholder(),
            SearchScope::Subfolders => t.search_subfolders(),
            SearchScope::WholeDisk => t.search_disk(),
        };
        let search_resp = ui.add(
            egui::TextEdit::singleline(&mut search)
                .desired_width(220.0)
                .hint_text(placeholder),
        );
        if state.focus_search {
            search_resp.request_focus();
        }
        if search_resp.changed() {
            actions.push(Action::ChangeSearch(search.clone()));
        }

        if state.searching {
            ui.spinner();
            ui.weak(t.found_count(state.global_results.len()));
        }
    });
    ui.add_space(4.0);

    actions
}
