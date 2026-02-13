use eframe::egui;
use uuid::Uuid;

use crate::app::VlairApp;
use crate::state::UnlockedView;

impl VlairApp {
    pub fn show_entry_list(&mut self, ui: &mut egui::Ui) -> Option<UnlockedView> {
        let mut next_view = None;

        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.search_query)
                    .desired_width(ui.available_width() - 80.0)
                    .hint_text("Search entries..."),
            );
            if ui.button("+ Add").clicked() {
                next_view = Some(UnlockedView::EditEntry(None));
            }
        });

        ui.add_space(5.0);
        ui.separator();

        let entries: Vec<(Uuid, String, String)> = if let Some(ref vault) = self.vault {
            if self.search_query.is_empty() {
                vault
                    .list_entries()
                    .iter()
                    .map(|m| (m.id, m.title.clone(), m.url.clone()))
                    .collect()
            } else {
                vault
                    .search(&self.search_query)
                    .iter()
                    .map(|m| (m.id, m.title.clone(), m.url.clone()))
                    .collect()
            }
        } else {
            vec![]
        };

        if entries.is_empty() {
            ui.add_space(20.0);
            ui.vertical_centered(|ui| {
                ui.label("No entries found.");
            });
        }

        egui::ScrollArea::vertical().show(ui, |ui| {
            for (id, title, url) in &entries {
                let is_selected = self.selected_entry == Some(*id);
                let response = ui.selectable_label(is_selected, format!("{title}\n  {url}"));
                if response.clicked() {
                    self.selected_entry = Some(*id);
                    next_view = Some(UnlockedView::Detail(*id));
                }
            }
        });

        next_view
    }
}
