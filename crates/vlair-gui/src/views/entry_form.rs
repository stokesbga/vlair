use eframe::egui;
use uuid::Uuid;

use crate::app::VlairApp;
use crate::state::UnlockedView;

impl VlairApp {
    pub fn show_entry_form(
        &mut self,
        ui: &mut egui::Ui,
        editing_id: Option<Uuid>,
    ) -> Option<UnlockedView> {
        let mut next_view = None;

        let title = if editing_id.is_some() {
            "Edit Entry"
        } else {
            "New Entry"
        };
        ui.heading(title);
        ui.add_space(10.0);

        egui::Grid::new("entry_form_grid")
            .num_columns(2)
            .spacing([10.0, 8.0])
            .show(ui, |ui| {
                ui.label("Title:");
                ui.text_edit_singleline(&mut self.edit_title);
                ui.end_row();

                ui.label("URL:");
                ui.text_edit_singleline(&mut self.edit_url);
                ui.end_row();

                ui.label("Username:");
                ui.text_edit_singleline(&mut self.edit_username);
                ui.end_row();

                ui.label("Password:");
                ui.horizontal(|ui| {
                    crate::widgets::password_field::password_field(
                        ui,
                        &mut self.edit_password,
                        &mut self.edit_password_visible,
                    );
                    if ui.small_button("Generate").clicked() {
                        let config = vlair_core::password_gen::PasswordGenConfig::default();
                        self.edit_password = vlair_core::password_gen::generate_password(&config);
                    }
                });
                ui.end_row();

                // Show strength meter
                ui.label("");
                crate::widgets::strength_meter::strength_meter(ui, &self.edit_password);
                ui.end_row();

                ui.label("TOTP Secret:");
                ui.text_edit_singleline(&mut self.edit_totp);
                ui.end_row();

                ui.label("Notes:");
                ui.add(
                    egui::TextEdit::multiline(&mut self.edit_notes)
                        .desired_rows(3)
                        .desired_width(300.0),
                );
                ui.end_row();
            });

        ui.add_space(15.0);
        ui.horizontal(|ui| {
            if ui.button("Save").clicked() {
                if self.edit_title.is_empty() {
                    self.error_message = Some("Title is required".to_string());
                } else {
                    self.save_entry(editing_id);
                    next_view = Some(UnlockedView::List);
                }
            }
            if ui.button("Cancel").clicked() {
                self.clear_edit_fields();
                next_view = if let Some(id) = editing_id {
                    Some(UnlockedView::Detail(id))
                } else {
                    Some(UnlockedView::List)
                };
            }
        });

        if let Some(ref err) = self.error_message {
            ui.add_space(10.0);
            ui.colored_label(egui::Color32::from_rgb(220, 50, 50), err);
        }

        next_view
    }
}
