//! User preferences that are saved together with the notes.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// When true the note windows are closed; the snackbar stays.
    pub notes_hidden: bool,
    /// Keep notes above other windows. The snackbar is always on top.
    pub always_on_top: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            notes_hidden: false,
            always_on_top: true,
        }
    }
}
