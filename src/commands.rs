//! Everything the user can ask the app to do, whether by clicking the bar,
//! a note, or pressing a shortcut. The UI only produces commands; the app
//! applies them.

use egui::{Key, KeyboardShortcut, Modifiers};

use crate::model::NoteId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    NewNote,
    ToggleNotesHidden,
    ToggleToolbar,
    TidyNotes,
    ToggleAlwaysOnTop,
    Quit,
    CloseNote(NoteId),
    CycleColor(NoteId),
}

const fn ctrl(key: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(Modifiers::COMMAND, key)
}

const fn ctrl_shift(key: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), key)
}

/// Checked in this order; the Ctrl+Shift one goes first so plain Ctrl
/// shortcuts don't swallow it.
const SHORTCUTS: [(KeyboardShortcut, Command); 6] = [
    (ctrl_shift(Key::A), Command::TidyNotes),
    (ctrl_shift(Key::B), Command::ToggleToolbar),
    (ctrl(Key::N), Command::NewNote),
    (ctrl(Key::H), Command::ToggleNotesHidden),
    (ctrl(Key::T), Command::ToggleAlwaysOnTop),
    (ctrl(Key::Q), Command::Quit),
];

/// Text shown in tooltips, e.g. "Ctrl+N".
pub fn shortcut_text(ctx: &egui::Context, command: Command) -> Option<String> {
    SHORTCUTS
        .iter()
        .find(|(_, c)| *c == command)
        .map(|(shortcut, _)| ctx.format_shortcut(shortcut))
}

/// Consumes the shortcuts pressed in the viewport `ctx` is drawing, so they
/// work from the bar and from every note.
pub fn from_shortcuts(ctx: &egui::Context) -> Vec<Command> {
    ctx.input_mut(|input| {
        SHORTCUTS
            .iter()
            .filter(|(shortcut, _)| input.consume_shortcut(shortcut))
            .map(|(_, command)| *command)
            .collect()
    })
}
