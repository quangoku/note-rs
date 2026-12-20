//! Persistence: the JSON notes file and the save timing.

mod autosave;
mod repository;

pub use autosave::AutoSave;
pub use repository::{NoteRepository, Snapshot};
