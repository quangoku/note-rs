//! Drawing code. Each view takes the data it shows and returns what the
//! user did; it never changes app state on its own (apart from text edits
//! written into the note it is given).

pub mod icons;
pub mod note_window;
pub mod snackbar;
pub mod tooltip;
