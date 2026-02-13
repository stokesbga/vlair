use uuid::Uuid;

/// Which sub-view is active within the unlocked state.
#[derive(Debug, Clone, PartialEq)]
pub enum UnlockedView {
    List,
    Detail(Uuid),
    EditEntry(Option<Uuid>), // None = new entry, Some = editing existing
    PasswordGenerator,
    Settings,
}

/// Top-level application state machine.
#[derive(Debug, Clone, PartialEq)]
pub enum AppState {
    /// Vault exists but is locked — show password prompt.
    Locked,
    /// No vault file found — show vault creation screen.
    Creating,
    /// Vault is unlocked — show the main UI.
    Unlocked(UnlockedView),
}
