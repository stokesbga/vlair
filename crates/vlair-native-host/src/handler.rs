use uuid::Uuid;

use vlair_core::password_gen::{self, PasswordGenConfig};
use vlair_core::vault::{Vault, VaultFile};

use crate::protocol::{EntryInfo, Request, Response};

pub struct Handler {
    vault: Vault,
    vault_file: VaultFile,
}

impl Handler {
    pub fn new(vault: Vault, vault_file: VaultFile) -> Self {
        Handler { vault, vault_file }
    }

    pub fn handle(&mut self, request: Request) -> Response {
        match request {
            Request::Status => {
                let status = if self.vault.is_unlocked() {
                    "unlocked"
                } else {
                    "locked"
                };
                Response::Status {
                    ok: true,
                    status: status.to_string(),
                }
            }

            Request::Unlock { password } => {
                match self.vault.unlock(&password, &self.vault_file.metadata) {
                    Ok(()) => Response::Status {
                        ok: true,
                        status: "unlocked".to_string(),
                    },
                    Err(e) => Response::error(format!("Unlock failed: {e}")),
                }
            }

            Request::Lock => {
                self.vault.lock();
                Response::Status {
                    ok: true,
                    status: "locked".to_string(),
                }
            }

            Request::Search { query } => {
                if !self.vault.is_unlocked() {
                    return Response::error("Vault is locked");
                }
                let entries: Vec<EntryInfo> = self
                    .vault
                    .search(&query)
                    .iter()
                    .map(|m| EntryInfo {
                        id: m.id.to_string(),
                        title: m.title.clone(),
                        url: m.url.clone(),
                    })
                    .collect();
                Response::Entries { ok: true, entries }
            }

            Request::GetCredentials { id } => {
                if !self.vault.is_unlocked() {
                    return Response::error("Vault is locked");
                }
                let uuid = match Uuid::parse_str(&id) {
                    Ok(u) => u,
                    Err(_) => return Response::error("Invalid entry ID"),
                };
                match self.vault.get_entry(&uuid) {
                    Ok(entry) => Response::Credentials {
                        ok: true,
                        username: entry.username.clone(),
                        password: entry.password.clone(),
                    },
                    Err(e) => Response::error(format!("Entry not found: {e}")),
                }
            }

            Request::GeneratePassword {
                length,
                uppercase,
                lowercase,
                digits,
                symbols,
            } => {
                let config = PasswordGenConfig {
                    length,
                    uppercase,
                    lowercase,
                    digits,
                    symbols,
                    exclude_ambiguous: false,
                };
                let password = password_gen::generate_password(&config);
                Response::Password {
                    ok: true,
                    password,
                }
            }
        }
    }
}
