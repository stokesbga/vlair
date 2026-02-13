use eframe::egui;

use crate::app::VlairApp;
use crate::state::AppState;

impl VlairApp {
    pub fn show_unlock_screen(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(80.0);
                ui.heading("Vlair Password Manager");
                ui.add_space(20.0);
                ui.label("Enter your master password to unlock the vault:");
                ui.add_space(10.0);

                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.password_input)
                        .password(true)
                        .desired_width(300.0)
                        .hint_text("Master password"),
                );

                // Auto-focus the password field
                if self.focus_password {
                    response.request_focus();
                    self.focus_password = false;
                }

                ui.add_space(10.0);

                let enter_pressed = ui.input(|i| i.key_pressed(egui::Key::Enter));
                if ui.button("Unlock").clicked() || enter_pressed {
                    self.try_unlock();
                }

                if let Some(ref err) = self.error_message {
                    ui.add_space(10.0);
                    ui.colored_label(egui::Color32::from_rgb(220, 50, 50), err);
                }
            });
        });
    }

    pub fn show_create_screen(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(80.0);
                ui.heading("Create New Vault");
                ui.add_space(20.0);
                ui.label("Choose a strong master password. This cannot be recovered.");
                ui.add_space(10.0);

                ui.add(
                    egui::TextEdit::singleline(&mut self.password_input)
                        .password(true)
                        .desired_width(300.0)
                        .hint_text("Master password"),
                );

                ui.add_space(5.0);

                ui.add(
                    egui::TextEdit::singleline(&mut self.password_confirm)
                        .password(true)
                        .desired_width(300.0)
                        .hint_text("Confirm password"),
                );

                ui.add_space(5.0);
                crate::widgets::strength_meter::strength_meter(ui, &self.password_input);

                ui.add_space(10.0);

                let enter_pressed = ui.input(|i| i.key_pressed(egui::Key::Enter));
                if ui.button("Create Vault").clicked() || enter_pressed {
                    if self.password_input.is_empty() {
                        self.error_message = Some("Password cannot be empty".to_string());
                    } else if self.password_input != self.password_confirm {
                        self.error_message = Some("Passwords do not match".to_string());
                    } else {
                        self.create_vault();
                    }
                }

                if let Some(ref err) = self.error_message {
                    ui.add_space(10.0);
                    ui.colored_label(egui::Color32::from_rgb(220, 50, 50), err);
                }
            });
        });

        // If vault was just created, transition to unlocked
        if self.vault.is_some() && self.vault.as_ref().unwrap().is_unlocked() {
            self.state = AppState::Unlocked(crate::state::UnlockedView::List);
        }
    }
}
