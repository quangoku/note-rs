//! One sticky note, drawn into its own window: a magnet at the top edge
//! that closes it, the text, the created date bottom-left and a
//! colour dot bottom-right. The paper fills the whole window.

use egui::viewport::ResizeDirection;
use egui::{
    Align2, Color32, CornerRadius, CursorIcon, Frame, Margin, PointerButton, Pos2, Rect, Response,
    RichText, Role, ScrollArea, Sense, Stroke, TextEdit, Ui, UiBuilder, ViewportCommand,
    WidgetInfo, pos2, vec2,
};

use super::icons::{self, Icon};
use crate::model::Note;
use crate::theme;

const PADDING_LEFT: f32 = 22.0;
const PADDING_RIGHT: f32 = 18.0;
/// Leaves room for the magnet above the text.
const PADDING_TOP: f32 = 48.0;
const FOOTER_HEIGHT: f32 = 36.0;
const MAGNET_RADIUS: f32 = 15.0;
/// The magnet sits just inside the top edge.
const MAGNET_Y: f32 = 24.0;

/// A click on one of the note's controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteAction {
    Close,
    CycleColor,
}

pub struct NoteOutput {
    pub action: Option<NoteAction>,
    /// The text changed this frame.
    pub edited: bool,
}

/// Draws `note` into the whole window. Text edits are written straight into
/// `note`; clicks come back as actions.
pub fn show(ui: &mut Ui, note: &mut Note, date_label: &str, focus_text: bool) -> NoteOutput {
    let colors = theme::paper(note.color);
    let paper = ui.ctx().viewport_rect();
    let painter = ui.painter().clone();
    painter.rect_filled(paper, CornerRadius::ZERO, colors.fill);

    window_drag(ui, paper);

    let content_left = paper.left() + PADDING_LEFT;
    let content_width = paper.width() - PADDING_LEFT - PADDING_RIGHT;
    let mut edited = false;

    // Text: fills the space down to the footer and scrolls when long.
    let body_rect = Rect::from_min_max(
        pos2(content_left, paper.top() + PADDING_TOP),
        pos2(content_left + content_width, paper.bottom() - FOOTER_HEIGHT),
    );
    ui.scope_builder(UiBuilder::new().max_rect(body_rect), |ui| {
        ScrollArea::vertical()
            .id_salt("body-scroll")
            .max_height(body_rect.height())
            .auto_shrink(false)
            .show(ui, |ui| {
                let body = ui.add(
                    TextEdit::multiline(&mut note.body)
                        .id_salt("body")
                        .font(theme::hand(19.0))
                        .text_color(theme::INK)
                        .hint_text(RichText::new("Write something...").color(theme::PLACEHOLDER))
                        .frame(Frame::NONE)
                        .margin(Margin::ZERO)
                        .desired_width(content_width)
                        .min_size(vec2(content_width, body_rect.height())),
                );
                if focus_text {
                    body.request_focus();
                }
                edited |= body.changed();
            });
    });

    // Footer: created date on the left.
    painter.text(
        pos2(content_left, paper.bottom() - FOOTER_HEIGHT / 2.0),
        Align2::LEFT_CENTER,
        date_label,
        theme::ui(12.0),
        theme::INK_MUTED,
    );

    let mut action = None;

    // Footer: colour dot on the right, showing the next colour.
    let dot_center = pos2(paper.right() - 34.0, paper.bottom() - FOOTER_HEIGHT / 2.0);
    let dot = control(
        ui,
        Rect::from_center_size(dot_center, vec2(32.0, 24.0)),
        "color-dot",
        &format!("Change note color (currently {})", note.color.label()),
    );
    let radius = if dot.hovered() { 8.0 } else { 7.0 };
    painter.circle(
        dot_center,
        radius,
        theme::paper(note.color.next()).fill,
        Stroke::new(1.5, Color32::from_rgba_unmultiplied(0x2B, 0x2A, 0x27, 115)),
    );
    if dot.clicked() {
        action = Some(NoteAction::CycleColor);
    }

    // Magnet: also the close button.
    let magnet_center = pos2(paper.center().x, paper.top() + MAGNET_Y);
    let magnet = control(
        ui,
        Rect::from_center_size(magnet_center, vec2(44.0, 36.0)),
        "magnet",
        "Delete note",
    );
    paint_magnet(ui, magnet_center, colors.magnet, magnet.hovered());
    if magnet.clicked() {
        action = Some(NoteAction::Close);
    }

    NoteOutput { action, edited }
}

/// The window has no native frame, so the paper supplies its resize targets.
fn resize_direction(paper: Rect, pos: Pos2) -> Option<ResizeDirection> {
    use ResizeDirection::*;
    const EDGE: f32 = 6.0;
    const CORNER: f32 = 16.0;
    let left = pos.x - paper.left();
    let right = paper.right() - pos.x;
    let top = pos.y - paper.top();
    let bottom = paper.bottom() - pos.y;
    if left.min(right) < CORNER && top.min(bottom) < CORNER {
        return Some(match (left < right, top < bottom) {
            (true, true) => NorthWest,
            (false, true) => NorthEast,
            (true, false) => SouthWest,
            (false, false) => SouthEast,
        });
    }
    if left < EDGE {
        Some(West)
    } else if right < EDGE {
        Some(East)
    } else if top < EDGE {
        Some(North)
    } else if bottom < EDGE {
        Some(South)
    } else {
        None
    }
}

fn window_drag(ui: &Ui, paper: Rect) {
    use ResizeDirection::*;
    let background = ui.interact(paper, ui.scope_id().with("paper-drag"), Sense::drag());
    let direction = background
        .hover_pos()
        .and_then(|pos| resize_direction(paper, pos));
    if let Some(direction) = direction {
        ui.ctx().set_cursor_icon(match direction {
            East | West => CursorIcon::ResizeHorizontal,
            North | South => CursorIcon::ResizeVertical,
            NorthEast | SouthWest => CursorIcon::ResizeNeSw,
            NorthWest | SouthEast => CursorIcon::ResizeNwSe,
        });
    }
    if background.drag_started_by(PointerButton::Primary) {
        let start = ui.input(|i| i.pointer.press_origin());
        let command = match start.and_then(|pos| resize_direction(paper, pos)) {
            Some(direction) => ViewportCommand::BeginResize(direction),
            None => ViewportCommand::StartDrag,
        };
        ui.ctx().send_viewport_cmd(command);
    }

    let corner = paper.right_bottom() - vec2(4.0, 4.0);
    let color = if direction == Some(SouthEast) {
        theme::INK
    } else {
        Color32::from_black_alpha(95)
    };
    for length in [4.0, 8.0] {
        ui.painter().line_segment(
            [corner - vec2(length, 0.0), corner - vec2(0.0, length)],
            Stroke::new(1.5, color),
        );
    }
}

fn control(ui: &Ui, rect: Rect, id: &str, name: &str) -> Response {
    // egui expands hit targets by this radius. Keep the resize strip clear.
    let rect = rect.shrink(ui.style().interaction.interact_radius);
    // Capture drags as well so pressing a button never starts moving the paper.
    let response = ui
        .interact(rect, ui.scope_id().with(id), Sense::click_and_drag())
        .on_hover_cursor(CursorIcon::PointingHand);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    response
}

fn paint_magnet(ui: &Ui, center: egui::Pos2, color: Color32, hovered: bool) {
    let painter = ui.painter();
    let radius = if hovered {
        MAGNET_RADIUS + 1.5
    } else {
        MAGNET_RADIUS
    };
    // Soft drop shadow, the disc, then a highlight on its upper half.
    painter.circle_filled(
        center + vec2(0.0, 3.0),
        radius + 1.0,
        Color32::from_black_alpha(60),
    );
    painter.circle_filled(center, radius, color);
    painter.circle_stroke(
        center,
        radius - 1.5,
        Stroke::new(1.5, Color32::from_white_alpha(40)),
    );
    icons::paint(
        painter,
        Rect::from_center_size(center, vec2(14.0, 14.0)),
        Icon::Close,
        Color32::WHITE,
        3.4,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{NoteId, PaperColor};
    use ResizeDirection::*;
    use egui::{Event, RawInput, ViewportId};

    fn press(pos: Pos2) -> Vec<ViewportCommand> {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let mut note = Note::new(NoteId(1), PaperColor::Yellow, 0, [0.0; 2]);
        let mut frame = |events| {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 220.0))),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                show(ui, &mut note, "Today", false);
            });
            output.textures_delta.clear();
            output
        };
        // egui hit-tests against the previous frame's widgets.
        let _ = frame(vec![Event::PointerMoved(pos)]);
        let output = frame(vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        }]);
        output.viewport_output[&ViewportId::ROOT].commands.clone()
    }

    #[test]
    fn resize_targets_follow_the_current_window_bounds() {
        for (x, y, direction) in [
            (2.0, 110.0, West),
            (398.0, 110.0, East),
            (200.0, 3.0, North),
            (200.0, 217.0, South),
            (12.0, 12.0, NorthWest),
            (388.0, 12.0, NorthEast),
            (12.0, 208.0, SouthWest),
            (388.0, 208.0, SouthEast),
        ] {
            let commands = press(pos2(x, y));
            assert!(
                commands.contains(&ViewportCommand::BeginResize(direction)),
                "{direction:?}: {commands:?}"
            );
            assert!(!commands.contains(&ViewportCommand::StartDrag));
        }
        for pos in [pos2(200.0, 110.0), pos2(200.0, 24.0), pos2(366.0, 202.0)] {
            let commands = press(pos);
            assert!(
                !commands.iter().any(|cmd| matches!(
                    cmd,
                    ViewportCommand::BeginResize(_) | ViewportCommand::StartDrag
                )),
                "{pos:?}: {commands:?}"
            );
        }
        assert!(press(pos2(40.0, 20.0)).contains(&ViewportCommand::StartDrag));
    }
}
