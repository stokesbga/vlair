use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Request {
    Status,
    Unlock { password: String },
    Lock,
    Search { query: String },
    GetCredentials { id: String },
    GeneratePassword {
        #[serde(default = "default_length")]
        length: usize,
        #[serde(default = "default_true")]
        uppercase: bool,
        #[serde(default = "default_true")]
        lowercase: bool,
        #[serde(default = "default_true")]
        digits: bool,
        #[serde(default)]
        symbols: bool,
    },
}

fn default_length() -> usize {
    20
}
fn default_true() -> bool {
    true
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Response {
    Status {
        ok: bool,
        status: String,
    },
    Entries {
        ok: bool,
        entries: Vec<EntryInfo>,
    },
    Credentials {
        ok: bool,
        username: String,
        password: String,
    },
    Password {
        ok: bool,
        password: String,
    },
    Success {
        ok: bool,
    },
    Error {
        ok: bool,
        error: String,
    },
}

#[derive(Debug, Serialize)]
pub struct EntryInfo {
    pub id: String,
    pub title: String,
    pub url: String,
}

impl Response {
    pub fn error(msg: impl Into<String>) -> Self {
        Response::Error {
            ok: false,
            error: msg.into(),
        }
    }

    pub fn ok() -> Self {
        Response::Success { ok: true }
    }
}
