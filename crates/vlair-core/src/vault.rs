use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zeroize::Zeroize;

use crate::crypto::{EncryptedBlob, KdfParams, MasterKey};
use crate::error::VaultError;

/// Metadata for a single entry — displayed in the list without decrypting the entry body.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntryMetadata {
    pub id: Uuid,
    pub title: String,
    pub url: String,
    pub modified_at: DateTime<Utc>,
}

/// A fully decrypted vault entry.
#[derive(Clone, Serialize, Deserialize)]
pub struct Entry {
    pub id: Uuid,
    pub title: String,
    pub url: String,
    pub username: String,
    pub password: String,
    pub notes: String,
    pub totp_secret: Option<String>,
    pub created_at: DateTime<Utc>,
    pub modified_at: DateTime<Utc>,
}

impl Drop for Entry {
    fn drop(&mut self) {
        self.password.zeroize();
        self.username.zeroize();
        self.notes.zeroize();
        if let Some(ref mut secret) = self.totp_secret {
            secret.zeroize();
        }
    }
}

impl Entry {
    pub fn new(title: String, url: String, username: String, password: String) -> Self {
        let now = Utc::now();
        Entry {
            id: Uuid::new_v4(),
            title,
            url,
            username,
            password,
            notes: String::new(),
            totp_secret: None,
            created_at: now,
            modified_at: now,
        }
    }

    pub fn metadata(&self) -> EntryMetadata {
        EntryMetadata {
            id: self.id,
            title: self.title.clone(),
            url: self.url.clone(),
            modified_at: self.modified_at,
        }
    }
}

/// The on-disk vault format (serialized as JSON).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultFile {
    pub version: u32,
    pub kdf: KdfParams,
    pub metadata: EncryptedBlob,
    pub entries: HashMap<String, EncryptedBlob>,
}

/// The in-memory vault. Holds the master key when unlocked.
pub struct Vault {
    pub kdf: KdfParams,
    master_key: Option<MasterKey>,
    metadata: Vec<EntryMetadata>,
    entries_raw: HashMap<String, EncryptedBlob>,
}

impl Vault {
    /// Create a new vault with the given master password.
    pub fn create(password: &str) -> Result<Self, VaultError> {
        let kdf = KdfParams::new_default();
        let master_key = MasterKey::derive(password.as_bytes(), &kdf)?;

        Ok(Vault {
            kdf,
            master_key: Some(master_key),
            metadata: Vec::new(),
            entries_raw: HashMap::new(),
        })
    }

    /// Load a vault from a VaultFile (remains locked until unlock() is called).
    pub fn from_file(file: VaultFile) -> Self {
        Vault {
            kdf: file.kdf,
            master_key: None,
            metadata: Vec::new(),
            entries_raw: file.entries,
        }
    }

    /// Unlock the vault by deriving the master key and decrypting the metadata index.
    pub fn unlock(&mut self, password: &str, encrypted_metadata: &EncryptedBlob) -> Result<(), VaultError> {
        let key = MasterKey::derive(password.as_bytes(), &self.kdf)?;

        // Try decrypting the metadata to verify the password
        let meta_json = key.decrypt(encrypted_metadata, b"vault-metadata")?;
        let metadata: Vec<EntryMetadata> = serde_json::from_slice(&meta_json)?;

        self.metadata = metadata;
        self.master_key = Some(key);
        Ok(())
    }

    /// Lock the vault — zeroizes the master key and clears decrypted data.
    pub fn lock(&mut self) {
        self.master_key = None;
        self.metadata.clear();
    }

    pub fn is_unlocked(&self) -> bool {
        self.master_key.is_some()
    }

    fn key(&self) -> Result<&MasterKey, VaultError> {
        self.master_key.as_ref().ok_or(VaultError::Locked)
    }

    /// List all entry metadata (vault must be unlocked).
    pub fn list_entries(&self) -> &[EntryMetadata] {
        &self.metadata
    }

    /// Search entries by title or URL (case-insensitive).
    pub fn search(&self, query: &str) -> Vec<&EntryMetadata> {
        let q = query.to_lowercase();
        self.metadata
            .iter()
            .filter(|m| m.title.to_lowercase().contains(&q) || m.url.to_lowercase().contains(&q))
            .collect()
    }

    /// Decrypt and return a single entry by ID.
    pub fn get_entry(&self, id: &Uuid) -> Result<Entry, VaultError> {
        let key = self.key()?;
        let id_str = id.to_string();
        let blob = self
            .entries_raw
            .get(&id_str)
            .ok_or_else(|| VaultError::EntryNotFound(id_str.clone()))?;

        let plaintext = key.decrypt(blob, id_str.as_bytes())?;
        let entry: Entry = serde_json::from_slice(&plaintext)?;
        Ok(entry)
    }

    /// Add a new entry to the vault.
    pub fn add_entry(&mut self, entry: Entry) -> Result<(), VaultError> {
        let key = self.key()?;
        let id_str = entry.id.to_string();
        let meta = entry.metadata();

        let plaintext = serde_json::to_vec(&entry)?;
        let blob = key.encrypt(&plaintext, id_str.as_bytes())?;

        self.entries_raw.insert(id_str, blob);
        self.metadata.push(meta);
        Ok(())
    }

    /// Update an existing entry.
    pub fn update_entry(&mut self, mut entry: Entry) -> Result<(), VaultError> {
        let key = self.key()?;
        let id_str = entry.id.to_string();

        if !self.entries_raw.contains_key(&id_str) {
            return Err(VaultError::EntryNotFound(id_str));
        }

        entry.modified_at = Utc::now();
        let meta = entry.metadata();

        let plaintext = serde_json::to_vec(&entry)?;
        let blob = key.encrypt(&plaintext, id_str.as_bytes())?;

        self.entries_raw.insert(id_str.clone(), blob);
        if let Some(m) = self.metadata.iter_mut().find(|m| m.id == entry.id) {
            *m = meta;
        }
        Ok(())
    }

    /// Delete an entry by ID.
    pub fn delete_entry(&mut self, id: &Uuid) -> Result<(), VaultError> {
        let id_str = id.to_string();
        self.entries_raw
            .remove(&id_str)
            .ok_or_else(|| VaultError::EntryNotFound(id_str))?;
        self.metadata.retain(|m| m.id != *id);
        Ok(())
    }

    /// Serialize the vault to a VaultFile for saving.
    pub fn to_file(&self) -> Result<VaultFile, VaultError> {
        let key = self.key()?;
        let meta_json = serde_json::to_vec(&self.metadata)?;
        let encrypted_metadata = key.encrypt(&meta_json, b"vault-metadata")?;

        Ok(VaultFile {
            version: 1,
            kdf: self.kdf.clone(),
            metadata: encrypted_metadata,
            entries: self.entries_raw.clone(),
        })
    }
}
