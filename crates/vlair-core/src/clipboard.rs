use std::thread;
use std::time::Duration;

use crate::error::ClipboardError;

/// Copy text to the system clipboard, then clear it after `timeout_secs` seconds.
pub fn copy_and_auto_clear(text: &str, timeout_secs: u64) -> Result<(), ClipboardError> {
    let mut clipboard =
        arboard::Clipboard::new().map_err(|e| ClipboardError::Failed(e.to_string()))?;

    clipboard
        .set_text(text)
        .map_err(|e| ClipboardError::Failed(e.to_string()))?;

    let timeout = Duration::from_secs(timeout_secs);
    thread::spawn(move || {
        thread::sleep(timeout);
        if let Ok(mut cb) = arboard::Clipboard::new() {
            let _ = cb.set_text("");
        }
    });

    Ok(())
}

/// Copy text to the clipboard without auto-clearing.
pub fn copy_to_clipboard(text: &str) -> Result<(), ClipboardError> {
    let mut clipboard =
        arboard::Clipboard::new().map_err(|e| ClipboardError::Failed(e.to_string()))?;
    clipboard
        .set_text(text)
        .map_err(|e| ClipboardError::Failed(e.to_string()))
}
