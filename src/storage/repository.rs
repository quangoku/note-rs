//! Reads and writes the notes file (JSON).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::model::{Note, Settings};

const FILE_VERSION: u32 = 1;
const APP_DIR: &str = "FridgeNote";
const FILE_NAME: &str = "notes.json";

/// Everything that is saved between runs.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub notes: Vec<Note>,
}

#[derive(Serialize, Deserialize)]
struct FileFormat {
    version: u32,
    #[serde(flatten)]
    snapshot: Snapshot,
}

pub struct NoteRepository {
    path: PathBuf,
}

impl NoteRepository {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// `<data dir>/FridgeNote/notes.json`, e.g. `%APPDATA%\FridgeNote\notes.json`.
    pub fn in_user_data_dir() -> Option<Self> {
        dirs::data_dir().map(|dir| Self::new(dir.join(APP_DIR).join(FILE_NAME)))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Loads the saved snapshot. A missing file is an empty snapshot.
    pub fn load(&self) -> io::Result<Snapshot> {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Snapshot::default()),
            Err(err) => return Err(err),
        };
        let file: FileFormat = serde_json::from_str(&text)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
        Ok(file.snapshot)
    }

    /// Like [`Self::load`], but a file that can't be read is moved aside
    /// (to `notes.json.broken`) so the next save can't overwrite it.
    pub fn load_or_recover(&self) -> Snapshot {
        match self.load() {
            Ok(snapshot) => snapshot,
            Err(err) => {
                let backup = self.path.with_extension("json.broken");
                log::error!(
                    "could not read {}: {err}; moving it to {}",
                    self.path.display(),
                    backup.display()
                );
                if let Err(err) = fs::rename(&self.path, &backup) {
                    log::error!("could not move the broken notes file: {err}");
                }
                Snapshot::default()
            }
        }
    }

    /// Writes the snapshot atomically: a temp file first, then a rename.
    pub fn save(&self, snapshot: &Snapshot) -> io::Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        let file = FileFormat {
            version: FILE_VERSION,
            snapshot: snapshot.clone(),
        };
        let json = serde_json::to_string_pretty(&file).map_err(io::Error::other)?;
        let temp = self.path.with_extension("json.tmp");
        fs::write(&temp, json)?;
        fs::rename(&temp, &self.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{NoteId, PaperColor};

    fn temp_repo(name: &str) -> NoteRepository {
        let dir =
            std::env::temp_dir().join(format!("fridge-note-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        NoteRepository::new(dir.join(FILE_NAME))
    }

    #[test]
    fn missing_file_loads_empty() {
        let repo = temp_repo("missing");
        assert_eq!(repo.load().unwrap(), Snapshot::default());
    }

    #[test]
    fn old_notes_use_the_original_paper_size() {
        let file: FileFormat = serde_json::from_str(
            r#"{"version":1,"notes":[{"id":1,"body":"Hello","created_at":0,"position":[20,30]}]}"#,
        )
        .unwrap();
        assert_eq!(file.snapshot.notes[0].size, [260.0, 300.0]);
    }

    #[test]
    fn save_then_load_round_trips() {
        let repo = temp_repo("roundtrip");
        let mut note = Note::new(NoteId(3), PaperColor::Mint, 1_700_000_000, [120.0, 80.0]);
        note.size = [420.0, 236.0];
        note.body = "Trứng, sữa tươi\nRau muống".into();
        let snapshot = Snapshot {
            settings: Settings {
                notes_hidden: true,
                always_on_top: false,
            },
            notes: vec![note],
        };

        repo.save(&snapshot).unwrap();
        assert_eq!(repo.load().unwrap(), snapshot);
    }

    #[test]
    fn broken_file_is_moved_aside() {
        let repo = temp_repo("broken");
        fs::create_dir_all(repo.path().parent().unwrap()).unwrap();
        fs::write(repo.path(), "{ not json").unwrap();

        assert_eq!(repo.load_or_recover(), Snapshot::default());
        assert!(!repo.path().exists());
        assert!(repo.path().with_extension("json.broken").exists());
    }
}
