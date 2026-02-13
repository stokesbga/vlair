use std::path::PathBuf;
use std::time::Instant;

use eframe::egui;
use uuid::Uuid;

use vlair_core::storage;
use vlair_core::vault::{Entry, Vault, VaultFile};

use crate::state::{AppState, UnlockedView};

pub struct VlairApp {
    pub state: AppState,
    pub vault: Option<Vault>,
    pub vault_path: PathBuf,
    pub vault_file_raw: Option<VaultFile>,
    last_activity: Instant,

    // Settings
    pub auto_lock_secs: u64,
    pub clipboard_clear_secs: u64,

    // UI state
    pub password_input: String,
    pub password_confirm: String,
    pub focus_password: bool,
    pub search_query: String,
    pub selected_entry: Option<Uuid>,
    pub error_message: Option<String>,
    pub status_message: Option<String>,
    pub show_password_detail: bool,
    pub confirm_delete: Option<Uuid>,

    // Entry edit form fields
    pub edit_title: String,
    pub edit_url: String,
    pub edit_username: String,
    pub edit_password: String,
    pub edit_password_visible: bool,
    pub edit_notes: String,
    pub edit_totp: String,

    // Password generator state
    pub gen_length: usize,
    pub gen_uppercase: bool,
    pub gen_lowercase: bool,
    pub gen_digits: bool,
    pub gen_symbols: bool,
    pub gen_exclude_ambiguous: bool,
    pub gen_preview: String,
}

impl VlairApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let vault_path = storage::default_vault_path();
        let (state, vault, vault_file_raw) = if vault_path.exists() {
            match storage::load_vault(&vault_path) {
                Ok(vf) => {
                    let vault = Vault::from_file(vf.clone());
                    (AppState::Locked, Some(vault), Some(vf))
                }
                Err(_) => (AppState::Creating, None, None),
            }
        } else {
            (AppState::Creating, None, None)
        };

        VlairApp {
            state,
            vault,
            vault_path,
            vault_file_raw,
            last_activity: Instant::now(),
            auto_lock_secs: 300,
            clipboard_clear_secs: 30,
            password_input: String::new(),
            password_confirm: String::new(),
            focus_password: true,
            search_query: String::new(),
            selected_entry: None,
            error_message: None,
            status_message: None,
            show_password_detail: false,
            confirm_delete: None,
            edit_title: String::new(),
            edit_url: String::new(),
            edit_username: String::new(),
            edit_password: String::new(),
            edit_password_visible: false,
            edit_notes: String::new(),
            edit_totp: String::new(),
            gen_length: 20,
            gen_uppercase: true,
            gen_lowercase: true,
            gen_digits: true,
            gen_symbols: true,
            gen_exclude_ambiguous: false,
            gen_preview: String::new(),
        }
    }

    pub fn try_unlock(&mut self) {
        if let (Some(ref mut vault), Some(ref vf)) = (&mut self.vault, &self.vault_file_raw) {
            match vault.unlock(&self.password_input, &vf.metadata) {
                Ok(()) => {
                    self.state = AppState::Unlocked(UnlockedView::List);
                    self.password_input.clear();
                    self.error_message = None;
                    self.last_activity = Instant::now();
                }
                Err(_) => {
                    self.error_message = Some("Incorrect password".to_string());
                    self.password_input.clear();
                }
            }
        }
    }

    pub fn create_vault(&mut self) {
        match Vault::create(&self.password_input) {
            Ok(vault) => {
                self.vault = Some(vault);
                self.save_vault();
                self.password_input.clear();
                self.password_confirm.clear();
                self.error_message = None;
                self.state = AppState::Unlocked(UnlockedView::List);
                self.last_activity = Instant::now();
            }
            Err(e) => {
                self.error_message = Some(format!("Failed to create vault: {e}"));
            }
        }
    }

    pub fn save_vault(&mut self) {
        if let Some(ref vault) = self.vault {
            match vault.to_file() {
                Ok(vf) => {
                    if let Err(e) = storage::save_vault(&self.vault_path, &vf) {
                        self.error_message = Some(format!("Failed to save: {e}"));
                    } else {
                        self.vault_file_raw = Some(vf);
                    }
                }
                Err(e) => {
                    self.error_message = Some(format!("Failed to save: {e}"));
                }
            }
        }
    }

    pub fn save_entry(&mut self, editing_id: Option<Uuid>) {
        if let Some(ref mut vault) = self.vault {
            let totp = if self.edit_totp.is_empty() {
                None
            } else {
                Some(self.edit_totp.clone())
            };

            if let Some(id) = editing_id {
                // Update existing
                if let Ok(mut entry) = vault.get_entry(&id) {
                    entry.title = self.edit_title.clone();
                    entry.url = self.edit_url.clone();
                    entry.username = self.edit_username.clone();
                    entry.password = self.edit_password.clone();
                    entry.notes = self.edit_notes.clone();
                    entry.totp_secret = totp;
                    let _ = vault.update_entry(entry);
                }
            } else {
                // Create new
                let mut entry = Entry::new(
                    self.edit_title.clone(),
                    self.edit_url.clone(),
                    self.edit_username.clone(),
                    self.edit_password.clone(),
                );
                entry.notes = self.edit_notes.clone();
                entry.totp_secret = totp;
                let _ = vault.add_entry(entry);
            }

            self.save_vault();
            self.clear_edit_fields();
            self.error_message = None;
        }
    }

    pub fn clear_edit_fields(&mut self) {
        self.edit_title.clear();
        self.edit_url.clear();
        self.edit_username.clear();
        self.edit_password.clear();
        self.edit_password_visible = false;
        self.edit_notes.clear();
        self.edit_totp.clear();
    }

    fn lock_vault(&mut self) {
        if let Some(ref mut vault) = self.vault {
            vault.lock();
        }
        self.state = AppState::Locked;
        self.search_query.clear();
        self.selected_entry = None;
        self.show_password_detail = false;
        self.confirm_delete = None;
        self.clear_edit_fields();
        self.password_input.clear();
        self.focus_password = true;
    }
}

impl eframe::App for VlairApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Auto-lock check
        if matches!(self.state, AppState::Unlocked(_)) {
            if self.last_activity.elapsed().as_secs() > self.auto_lock_secs {
                self.lock_vault();
            }
        }

        // Request periodic repaint for TOTP countdown and auto-lock
        ctx.request_repaint_after(std::time::Duration::from_secs(1));

        // Track activity on input
        if ctx.input(|i| {
            i.pointer.any_click()
                || i.key_pressed(egui::Key::Enter)
                || i.events.iter().any(|e| matches!(e, egui::Event::Text(_)))
        }) {
            self.last_activity = Instant::now();
        }

        // Keyboard shortcuts
        if matches!(self.state, AppState::Unlocked(_)) {
            if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::L)) {
                self.lock_vault();
                return;
            }
            if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::N)) {
                self.clear_edit_fields();
                self.state = AppState::Unlocked(UnlockedView::EditEntry(None));
            }
        }

        match self.state.clone() {
            AppState::Locked => {
                self.show_unlock_screen(ctx);
            }
            AppState::Creating => {
                self.show_create_screen(ctx);
            }
            AppState::Unlocked(view) => {
                self.show_main_ui(ctx, view);
            }
        }
    }
}

impl VlairApp {
    fn show_main_ui(&mut self, ctx: &egui::Context, current_view: UnlockedView) {
        // Top panel with toolbar
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Vlair");
                ui.separator();
                if ui.button("Lock").clicked() {
                    self.lock_vault();
                }
                if ui.button("Generator").clicked() {
                    self.state = AppState::Unlocked(UnlockedView::PasswordGenerator);
                }
                if ui.button("Settings").clicked() {
                    self.state = AppState::Unlocked(UnlockedView::Settings);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(ref msg) = self.status_message {
                        ui.label(
                            egui::RichText::new(msg)
                                .color(egui::Color32::from_rgb(100, 200, 100))
                                .small(),
                        );
                    }
                });
            });
        });

        match current_view {
            UnlockedView::List => {
                // Side panel with list, main panel empty or with hint
                egui::CentralPanel::default().show(ctx, |ui| {
                    if let Some(next) = self.show_entry_list(ui) {
                        self.state = AppState::Unlocked(next);
                    }
                });
            }
            UnlockedView::Detail(id) => {
                egui::SidePanel::left("entry_sidebar")
                    .default_width(250.0)
                    .show(ctx, |ui| {
                        if let Some(next) = self.show_entry_list(ui) {
                            self.state = AppState::Unlocked(next);
                        }
                    });
                egui::CentralPanel::default().show(ctx, |ui| {
                    if let Some(next) = self.show_entry_detail(ui, id) {
                        self.state = AppState::Unlocked(next);
                    }
                });
            }
            UnlockedView::EditEntry(editing_id) => {
                egui::SidePanel::left("entry_sidebar")
                    .default_width(250.0)
                    .show(ctx, |ui| {
                        if let Some(next) = self.show_entry_list(ui) {
                            self.state = AppState::Unlocked(next);
                        }
                    });
                egui::CentralPanel::default().show(ctx, |ui| {
                    if let Some(next) = self.show_entry_form(ui, editing_id) {
                        self.state = AppState::Unlocked(next);
                    }
                });
            }
            UnlockedView::PasswordGenerator => {
                egui::CentralPanel::default().show(ctx, |ui| {
                    if let Some(next) = self.show_password_generator(ui) {
                        self.state = AppState::Unlocked(next);
                    }
                });
            }
            UnlockedView::Settings => {
                egui::CentralPanel::default().show(ctx, |ui| {
                    if let Some(next) = self.show_settings(ui) {
                        self.state = AppState::Unlocked(next);
                    }
                });
            }
        }
    }
}
