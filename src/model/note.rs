//! The note itself: plain data, no UI types.

use serde::{Deserialize, Serialize};

/// Stable identifier of a note, unique within one notes file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NoteId(pub u64);

/// The paper colour of a note. The actual RGB values live in `theme`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaperColor {
    #[default]
    Yellow,
    Pink,
    Mint,
    Blue,
    Orange,
}

impl PaperColor {
    pub const ALL: [PaperColor; 5] = [
        PaperColor::Yellow,
        PaperColor::Pink,
        PaperColor::Mint,
        PaperColor::Blue,
        PaperColor::Orange,
    ];

    /// The colour used for the `n`-th note, so new notes take turns.
    pub fn nth(n: usize) -> Self {
        Self::ALL[n % Self::ALL.len()]
    }

    /// The colour that comes after this one when the colour dot is clicked.
    pub fn next(self) -> Self {
        let index = Self::ALL.iter().position(|c| *c == self).unwrap_or(0);
        Self::nth(index + 1)
    }

    /// Human-readable name for the color button's accessibility label.
    pub fn label(self) -> &'static str {
        match self {
            PaperColor::Yellow => "yellow",
            PaperColor::Pink => "pink",
            PaperColor::Mint => "mint green",
            PaperColor::Blue => "blue",
            PaperColor::Orange => "orange",
        }
    }
}

/// A sticky note as it is stored on disk.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub id: NoteId,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub color: PaperColor,
    /// Creation time, in seconds since the Unix epoch (UTC).
    pub created_at: i64,
    /// Top-left corner of the note window on screen, in logical points.
    pub position: [f32; 2],
    /// Width and height in logical points. Older files used a fixed paper size.
    #[serde(default = "Note::default_size")]
    pub size: [f32; 2],
}

impl Note {
    pub const fn default_size() -> [f32; 2] {
        [260.0, 300.0]
    }

    pub fn new(id: NoteId, color: PaperColor, created_at: i64, position: [f32; 2]) -> Self {
        Self {
            id,
            body: String::new(),
            color,
            created_at,
            position,
            size: Self::default_size(),
        }
    }

    /// True when the note has no visible text.
    pub fn is_blank(&self) -> bool {
        self.body.trim().is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_cycle_through_every_paper_and_wrap() {
        let mut color = PaperColor::Yellow;
        for expected in PaperColor::ALL.iter().skip(1) {
            color = color.next();
            assert_eq!(color, *expected);
        }
        assert_eq!(color.next(), PaperColor::Yellow);
    }

    #[test]
    fn blank_ignores_whitespace() {
        let mut note = Note::new(NoteId(1), PaperColor::Yellow, 0, [0.0, 0.0]);
        assert!(note.is_blank());
        note.body = "  \n ".into();
        assert!(note.is_blank());
        note.body = "Đi chợ".into();
        assert!(!note.is_blank());
    }
}
