use eframe::egui;
use uuid::Uuid;

use crate::app::VlairApp;
use crate::state::UnlockedView;

impl VlairApp {
    pub fn show_entry_detail(&mut self, ui: &mut egui::Ui, entry_id: Uuid) -> Option<UnlockedView> {
        let mut next_view = None;

        let entry = match self.vault.as_ref().and_then(|v| v.get_entry(&entry_id).ok()) {
            Some(e) => e,
            None => {
                ui.label("Entry not found.");
                return Some(UnlockedView::List);
            }
        };

        ui.heading(&entry.title);
        ui.add_space(10.0);

        egui::Grid::new("entry_detail_grid")
            .num_columns(2)
            .spacing([10.0, 8.0])
            .show(ui, |ui| {
                ui.label("URL:");
                ui.label(&entry.url);
                ui.end_row();

                ui.label("Username:");
                ui.horizontal(|ui| {
                    ui.label(&entry.username);
                    if ui.small_button("Copy").clicked() {
                        let _ = vlair_core::clipboard::copy_and_auto_clear(
                            &entry.username,
                            self.clipboard_clear_secs,
                        );
                        self.status_message = Some("Username copied".to_string());
                    }
                });
                ui.end_row();

                ui.label("Password:");
                ui.horizontal(|ui| {
                    if self.show_password_detail {
                        ui.label(&entry.password);
                    } else {
                        ui.label("••••••••••••");
                    }
                    if ui
                        .small_button(if self.show_password_detail {
                            "Hide"
                        } else {
                            "Show"
                        })
                        .clicked()
                    {
                        self.show_password_detail = !self.show_password_detail;
                    }
                    if ui.small_button("Copy").clicked() {
                        let _ = vlair_core::clipboard::copy_and_auto_clear(
                            &entry.password,
                            self.clipboard_clear_secs,
                        );
                        self.status_message = Some("Password copied (auto-clears)".to_string());
                    }
                });
                ui.end_row();

                if let Some(ref totp_secret) = entry.totp_secret {
                    ui.label("TOTP:");
                    ui.horizontal(|ui| {
                        match vlair_core::totp::generate_totp_with_remaining(totp_secret) {
                            Ok((code, remaining)) => {
                                ui.label(
                                    egui::RichText::new(&code)
                                        .monospace()
                                        .size(18.0),
                                );
                                ui.label(format!("({remaining}s)"));
                                if ui.small_button("Copy").clicked() {
                                    let _ = vlair_core::clipboard::copy_and_auto_clear(
                                        &code,
                                        self.clipboard_clear_secs,
                                    );
                                    self.status_message =
                                        Some("TOTP code copied".to_string());
                                }
                            }
                            Err(_) => {
                                ui.colored_label(
                                    egui::Color32::from_rgb(220, 50, 50),
                                    "Invalid TOTP secret",
                                );
                            }
                        }
                    });
                    ui.end_row();
                }

                if !entry.notes.is_empty() {
                    ui.label("Notes:");
                    ui.label(&entry.notes);
                    ui.end_row();
                }
            });

        ui.add_space(15.0);
        ui.horizontal(|ui| {
            if ui.button("Edit").clicked() {
                // Pre-fill the edit form
                self.edit_title = entry.title.clone();
                self.edit_url = entry.url.clone();
                self.edit_username = entry.username.clone();
                self.edit_password = entry.password.clone();
                self.edit_notes = entry.notes.clone();
                self.edit_totp = entry.totp_secret.clone().unwrap_or_default();
                next_view = Some(UnlockedView::EditEntry(Some(entry_id)));
            }
            if ui.button("Delete").clicked() {
                self.confirm_delete = Some(entry_id);
            }
            if ui.button("Back").clicked() {
                self.show_password_detail = false;
                next_view = Some(UnlockedView::List);
            }
        });

        // Delete confirmation dialog
        if self.confirm_delete == Some(entry_id) {
            ui.add_space(10.0);
            ui.colored_label(
                egui::Color32::from_rgb(220, 50, 50),
                "Are you sure you want to delete this entry?",
            );
            ui.horizontal(|ui| {
                if ui.button("Yes, Delete").clicked() {
                    if let Some(ref mut vault) = self.vault {
                        let _ = vault.delete_entry(&entry_id);
                        self.save_vault();
                    }
                    self.confirm_delete = None;
                    self.show_password_detail = false;
                    next_view = Some(UnlockedView::List);
                }
                if ui.button("Cancel").clicked() {
                    self.confirm_delete = None;
                }
            });
        }

        next_view
    }
}
