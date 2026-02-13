use eframe::egui;

use crate::app::VlairApp;
use crate::state::UnlockedView;
use vlair_core::password_gen::{self, PasswordGenConfig};

impl VlairApp {
    pub fn show_password_generator(&mut self, ui: &mut egui::Ui) -> Option<UnlockedView> {
        let mut next_view = None;

        ui.heading("Password Generator");
        ui.add_space(10.0);

        egui::Grid::new("pwgen_grid")
            .num_columns(2)
            .spacing([10.0, 8.0])
            .show(ui, |ui| {
                ui.label("Length:");
                ui.add(egui::Slider::new(&mut self.gen_length, 4..=128));
                ui.end_row();

                ui.label("Uppercase (A-Z):");
                ui.checkbox(&mut self.gen_uppercase, "");
                ui.end_row();

                ui.label("Lowercase (a-z):");
                ui.checkbox(&mut self.gen_lowercase, "");
                ui.end_row();

                ui.label("Digits (0-9):");
                ui.checkbox(&mut self.gen_digits, "");
                ui.end_row();

                ui.label("Symbols (!@#...):");
                ui.checkbox(&mut self.gen_symbols, "");
                ui.end_row();

                ui.label("Exclude ambiguous:");
                ui.checkbox(&mut self.gen_exclude_ambiguous, "");
                ui.end_row();
            });

        ui.add_space(10.0);

        if ui.button("Generate").clicked() || self.gen_preview.is_empty() {
            let config = PasswordGenConfig {
                length: self.gen_length,
                uppercase: self.gen_uppercase,
                lowercase: self.gen_lowercase,
                digits: self.gen_digits,
                symbols: self.gen_symbols,
                exclude_ambiguous: self.gen_exclude_ambiguous,
            };
            self.gen_preview = password_gen::generate_password(&config);
        }

        ui.add_space(5.0);
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(&self.gen_preview)
                        .monospace()
                        .size(16.0),
                );
                if ui.small_button("Copy").clicked() {
                    let _ = vlair_core::clipboard::copy_and_auto_clear(
                        &self.gen_preview,
                        self.clipboard_clear_secs,
                    );
                    self.status_message = Some("Password copied".to_string());
                }
            });
            crate::widgets::strength_meter::strength_meter(ui, &self.gen_preview);
        });

        ui.add_space(10.0);
        if ui.button("Back").clicked() {
            next_view = Some(UnlockedView::List);
        }

        next_view
    }
}
