//! Saves which lessons you passed and the code you wrote, so you can quit and resume.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[derive(Default, Serialize, Deserialize)]
pub struct Progress {
    #[serde(default)]
    pub passed: BTreeSet<String>,
    #[serde(default)]
    pub code: BTreeMap<String, String>,
}

/// `~/.rustcourse` (or `%USERPROFILE%\.rustcourse` on Windows).
pub fn root_dir() -> PathBuf {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    home.join(".rustcourse")
}

impl Progress {
    fn path() -> PathBuf {
        root_dir().join("progress.json")
    }

    pub fn load() -> Self {
        std::fs::read_to_string(Self::path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let _ = std::fs::create_dir_all(root_dir());
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(Self::path(), json);
        }
    }
}
