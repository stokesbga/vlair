use std::fs;
use std::path::{Path, PathBuf};

use crate::error::VaultError;
use crate::vault::VaultFile;

/// Returns the default vault file path for the current platform.
/// Linux: ~/.local/share/vlair/vault.vlair
/// macOS: ~/Library/Application Support/vlair/vault.vlair
/// Windows: %APPDATA%/vlair/vault.vlair
pub fn default_vault_path() -> PathBuf {
    let data_dir = dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("vlair");
    data_dir.join("vault.vlair")
}

/// Load a vault file from disk.
pub fn load_vault(path: &Path) -> Result<VaultFile, VaultError> {
    if !path.exists() {
        return Err(VaultError::NotFound(path.display().to_string()));
    }
    let data = fs::read(path)?;
    let vault_file: VaultFile =
        serde_json::from_slice(&data).map_err(|e| VaultError::Corrupted(e.to_string()))?;
    Ok(vault_file)
}

/// Save a vault file to disk using atomic write (write to temp, then rename).
pub fn save_vault(path: &Path, vault_file: &VaultFile) -> Result<(), VaultError> {
    // Ensure parent directory exists
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let data = serde_json::to_vec_pretty(vault_file)?;

    // Atomic write: write to a temp file in the same directory, then rename
    let temp_path = path.with_extension("vlair.tmp");
    fs::write(&temp_path, &data)?;
    fs::rename(&temp_path, path)?;

    Ok(())
}
