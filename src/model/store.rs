//! In-memory collection of notes. Every mutation goes through here so the
//! store can tell the app when something needs saving.

use super::note::{Note, NoteId, PaperColor};

#[derive(Debug, Default)]
pub struct NoteStore {
    notes: Vec<Note>,
    next_id: u64,
    dirty: bool,
}

impl NoteStore {
    pub fn from_notes(notes: Vec<Note>) -> Self {
        let next_id = notes.iter().map(|n| n.id.0).max().map_or(1, |max| max + 1);
        Self {
            notes,
            next_id,
            dirty: false,
        }
    }

    pub fn notes(&self) -> &[Note] {
        &self.notes
    }

    pub fn ids(&self) -> Vec<NoteId> {
        self.notes.iter().map(|n| n.id).collect()
    }

    pub fn len(&self) -> usize {
        self.notes.len()
    }

    pub fn get(&self, id: NoteId) -> Option<&Note> {
        self.notes.iter().find(|n| n.id == id)
    }

    /// Adds an empty note; the colour rotates with each new note.
    pub fn create(&mut self, created_at: i64, position: [f32; 2]) -> NoteId {
        let id = NoteId(self.next_id);
        self.next_id += 1;
        let color = PaperColor::nth(self.notes.len());
        self.notes.push(Note::new(id, color, created_at, position));
        self.dirty = true;
        id
    }

    pub fn remove(&mut self, id: NoteId) -> Option<Note> {
        let index = self.notes.iter().position(|n| n.id == id)?;
        self.dirty = true;
        Some(self.notes.remove(index))
    }

    /// Runs `edit` on one note. `edit` returns whether it changed anything,
    /// which decides if the store needs saving.
    pub fn edit(&mut self, id: NoteId, edit: impl FnOnce(&mut Note) -> bool) -> bool {
        let Some(note) = self.notes.iter_mut().find(|n| n.id == id) else {
            return false;
        };
        let changed = edit(note);
        self.dirty |= changed;
        changed
    }

    pub fn cycle_color(&mut self, id: NoteId) {
        self.edit(id, |note| {
            note.color = note.color.next();
            true
        });
    }

    pub fn set_position(&mut self, id: NoteId, position: [f32; 2]) {
        self.edit(id, |note| {
            let moved = note.position != position;
            note.position = position;
            moved
        });
    }

    /// Marks the store as needing a save (used for settings changes).
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// Returns whether there were unsaved changes, and clears the flag.
    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_continue_after_loaded_notes() {
        let loaded = vec![Note::new(NoteId(7), PaperColor::Pink, 0, [0.0, 0.0])];
        let mut store = NoteStore::from_notes(loaded);
        assert!(!store.take_dirty());
        assert_eq!(store.create(1, [0.0, 0.0]), NoteId(8));
        assert!(store.take_dirty());
        assert!(!store.take_dirty());
    }

    #[test]
    fn edit_marks_dirty_only_when_changed() {
        let mut store = NoteStore::default();
        let id = store.create(0, [10.0, 10.0]);
        store.take_dirty();

        store.set_position(id, [10.0, 10.0]);
        assert!(!store.take_dirty());

        store.set_position(id, [20.0, 10.0]);
        assert!(store.take_dirty());
        assert_eq!(store.get(id).unwrap().position, [20.0, 10.0]);
    }

    #[test]
    fn remove_and_cycle_color() {
        let mut store = NoteStore::default();
        let a = store.create(0, [0.0, 0.0]);
        let b = store.create(0, [0.0, 0.0]);
        assert_eq!(store.get(b).unwrap().color, PaperColor::Pink);

        store.cycle_color(b);
        assert_eq!(store.get(b).unwrap().color, PaperColor::Mint);

        assert!(store.remove(a).is_some());
        assert!(store.remove(a).is_none());
        assert_eq!(store.ids(), vec![b]);
    }
}
