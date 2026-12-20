//! Data model: notes, settings and the in-memory store. No UI or IO here.

mod note;
mod settings;
mod store;

pub use note::{Note, NoteId, PaperColor};
pub use settings::Settings;
pub use store::NoteStore;
