//! Window sizes and where windows go on screen. Pure geometry, so it can be
//! tested without opening windows.

use egui::{Pos2, Vec2, pos2, vec2};

use crate::model::Note;

// Every window is exactly the size of what it shows, with nothing
// see-through around it, so the rounded corners, outline and shadow that
// Windows draws around a window fit it closely.

pub const BAR_PADDING: f32 = 6.0;
pub const BAR_BUTTON: f32 = 36.0;
pub const BAR_GAP: f32 = 3.0;
pub const BAR_DIVIDER_WIDTH: f32 = 11.0;
/// Five square buttons and two dividers, with a gap between each item.
pub const BAR_SIZE: Vec2 = vec2(
    2.0 * BAR_PADDING + 5.0 * BAR_BUTTON + 2.0 * BAR_DIVIDER_WIDTH + 6.0 * BAR_GAP,
    2.0 * BAR_PADDING + BAR_BUTTON,
);
/// Gap between the top of the screen and the bar.
const BAR_TOP_GAP: f32 = 12.0;
/// Notes the app places itself (new ones, tidy up) start below the bar.
const NOTES_TOP: f32 = BAR_TOP_GAP + BAR_SIZE.y + 16.0;

/// Leave room for the magnet, editor, date and color control.
pub const MIN_NOTE_SIZE: Vec2 = vec2(180.0, 160.0);

/// Gap between the bar and a tooltip below it.
pub const TOOLTIP_GAP: f32 = 8.0;

/// Screen size assumed until the real one is known.
pub const FALLBACK_SCREEN: Vec2 = vec2(1920.0, 1080.0);

/// Top centre of the screen.
pub fn bar_position(screen: Vec2) -> Pos2 {
    pos2(((screen.x - BAR_SIZE.x) / 2.0).max(0.0), BAR_TOP_GAP)
}

/// Where the `n`-th new note lands: spots spread over the upper part of
/// the screen (as in the prototype), shifted a little on each round so
/// notes don't stack exactly.
pub fn new_note_position(n: usize, screen: Vec2) -> Pos2 {
    const SPOTS: [[f32; 2]; 6] = [
        [0.14, 0.11],
        [0.39, 0.16],
        [0.64, 0.10],
        [0.23, 0.41],
        [0.52, 0.45],
        [0.75, 0.38],
    ];
    let spot = SPOTS[n % SPOTS.len()];
    let shift = (n / SPOTS.len()) as f32 * 24.0;
    clamp_to_screen(
        pos2(spot[0] * screen.x + shift, spot[1] * screen.y + shift),
        Note::default_size().into(),
        screen,
    )
}

/// Neat rows from the top-left corner, wrapping at the screen edge.
pub fn tidy_positions(sizes: impl IntoIterator<Item = Vec2>, screen: Vec2) -> Vec<Pos2> {
    const LEFT: f32 = 32.0;
    const GAP: f32 = 8.0;
    let mut next = pos2(LEFT, NOTES_TOP);
    let mut row_height = 0.0_f32;
    sizes
        .into_iter()
        .map(|size| {
            if next.x > LEFT && next.x + size.x > screen.x {
                next.x = LEFT;
                next.y += row_height + GAP;
                row_height = 0.0;
            }
            let position = clamp_to_screen(next, size, screen);
            next.x += size.x + GAP;
            row_height = row_height.max(size.y);
            position
        })
        .collect()
}

/// Keeps a note on screen and below the bar (unless the screen is too
/// short for both, where staying on screen wins).
fn clamp_to_screen(pos: Pos2, size: Vec2, screen: Vec2) -> Pos2 {
    let max = (screen - size).max(Vec2::ZERO);
    pos2(
        pos.x.clamp(0.0, max.x),
        pos.y.max(NOTES_TOP).min(max.y).max(0.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bar_is_centered_at_the_top() {
        let screen = vec2(1920.0, 1080.0);
        let pos = bar_position(screen);
        assert_eq!(pos.x + BAR_SIZE.x / 2.0, screen.x / 2.0);
        assert_eq!(pos.y, BAR_TOP_GAP);
    }

    #[test]
    fn new_notes_stay_on_screen() {
        let screen = vec2(1280.0, 720.0);
        let size = Vec2::from(Note::default_size());
        for n in 0..40 {
            let pos = new_note_position(n, screen);
            assert!(pos.x >= 0.0 && pos.x + size.x <= screen.x);
            assert!(pos.y >= NOTES_TOP && pos.y + size.y <= screen.y);
        }
    }

    #[test]
    fn tidy_wraps_into_rows() {
        let screen = vec2(1280.0, 1080.0);
        let positions = tidy_positions([Note::default_size().into(); 5], screen);
        assert_eq!(positions[3].y, positions[0].y);
        assert!(positions[4].y > positions[0].y);
        assert!(positions[0].y >= NOTES_TOP);
        assert_eq!(positions[4].x, positions[0].x);
    }

    #[test]
    fn tidy_uses_each_width_and_the_tallest_note_in_a_row() {
        let sizes = [vec2(410.0, 370.0), vec2(200.0, 180.0), vec2(300.0, 200.0)];
        let positions = tidy_positions(sizes, vec2(800.0, 800.0));
        assert_eq!(positions[1], positions[0] + vec2(418.0, 0.0));
        assert_eq!(positions[2], positions[0] + vec2(0.0, 378.0));
    }
}
