//! Window sizes and where windows go on screen. Pure geometry, so it can be
//! tested without opening windows.

use egui::{Pos2, Vec2, pos2, vec2};

// Every window is exactly the size of what it shows, with nothing
// see-through around it, so the rounded corners, outline and shadow that
// Windows draws around a window fit it closely.

/// The snackbar's window.
pub const BAR_SIZE: Vec2 = vec2(404.0, 48.0);
/// Gap between the top of the screen and the bar.
const BAR_TOP_GAP: f32 = 12.0;
/// Notes the app places itself (new ones, tidy up) start below the bar.
const NOTES_TOP: f32 = BAR_TOP_GAP + BAR_SIZE.y + 16.0;

/// A note's window: the paper.
pub const NOTE_SIZE: Vec2 = vec2(260.0, 300.0);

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
        screen,
    )
}

/// Neat rows from the top-left corner, wrapping at the screen edge.
pub fn tidy_positions(count: usize, screen: Vec2) -> Vec<Pos2> {
    const START: Vec2 = vec2(32.0, NOTES_TOP);
    const GAP: f32 = 8.0;
    let step = NOTE_SIZE + vec2(GAP, GAP);
    let columns = (((screen.x - START.x) / step.x).floor() as usize).max(1);
    (0..count)
        .map(|i| {
            let (row, col) = (i / columns, i % columns);
            clamp_to_screen(
                pos2(START.x + col as f32 * step.x, START.y + row as f32 * step.y),
                screen,
            )
        })
        .collect()
}

/// Keeps a note on screen and below the bar (unless the screen is too
/// short for both, where staying on screen wins).
fn clamp_to_screen(pos: Pos2, screen: Vec2) -> Pos2 {
    let max = (screen - NOTE_SIZE).max(Vec2::ZERO);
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
        for n in 0..40 {
            let pos = new_note_position(n, screen);
            assert!(pos.x >= 0.0 && pos.x + NOTE_SIZE.x <= screen.x);
            assert!(pos.y >= NOTES_TOP && pos.y + NOTE_SIZE.y <= screen.y);
        }
    }

    #[test]
    fn tidy_wraps_into_rows() {
        let screen = vec2(1280.0, 1080.0);
        let positions = tidy_positions(5, screen);
        // 1280 px fits 4 notes of 308 px per row.
        assert_eq!(positions[3].y, positions[0].y);
        assert!(positions[4].y > positions[0].y);
        assert!(positions[0].y >= NOTES_TOP);
        assert_eq!(positions[4].x, positions[0].x);
    }
}
