use eframe::egui;

use crate::app::VlairApp;
use crate::state::UnlockedView;

impl VlairApp {
    pub fn show_settings(&mut self, ui: &mut egui::Ui) -> Option<UnlockedView> {
        let mut next_view = None;

        ui.heading("Settings");
        ui.add_space(10.0);

        egui::Grid::new("settings_grid")
            .num_columns(2)
            .spacing([10.0, 8.0])
            .show(ui, |ui| {
                ui.label("Auto-lock timeout (minutes):");
                let mut minutes = self.auto_lock_secs / 60;
                if ui
                    .add(egui::Slider::new(&mut minutes, 1..=60))
                    .changed()
                {
                    self.auto_lock_secs = minutes * 60;
                }
                ui.end_row();

                ui.label("Clipboard auto-clear (seconds):");
                ui.add(egui::Slider::new(&mut self.clipboard_clear_secs, 5..=120));
                ui.end_row();
            });

        ui.add_space(15.0);
        if ui.button("Back").clicked() {
            next_view = Some(UnlockedView::List);
        }

        next_view
    }
}
