//! One sticky note, drawn into its own window: a magnet at the top edge
//! that closes it, a title, the body, the created date bottom-left and a
//! colour dot bottom-right. The paper fills the whole window.

use egui::{
    Align2, Color32, CornerRadius, CursorIcon, Frame, Margin, Pos2, Rect, Response, RichText, Role,
    ScrollArea, Sense, Stroke, TextEdit, Ui, UiBuilder, ViewportCommand, WidgetInfo, pos2, vec2,
};

use super::icons::{self, Icon};
use crate::layout::NOTE_SIZE;
use crate::model::Note;
use crate::theme;

const PADDING_LEFT: f32 = 22.0;
const PADDING_RIGHT: f32 = 18.0;
/// Leaves room for the magnet above the title.
const PADDING_TOP: f32 = 48.0;
const TITLE_HEIGHT: f32 = 40.0;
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
    /// The title or body text changed this frame.
    pub edited: bool,
}

/// Draws `note` into the whole window. Text edits are written straight into
/// `note`; clicks come back as actions.
pub fn show(ui: &mut Ui, note: &mut Note, date_label: &str, focus_title: bool) -> NoteOutput {
    let colors = theme::paper(note.color);
    let paper = Rect::from_min_size(Pos2::ZERO, NOTE_SIZE);
    let painter = ui.painter().clone();
    painter.rect_filled(paper, CornerRadius::ZERO, colors.fill);

    // Dragging the paper moves the window. Everything added below sits on
    // top of it and keeps its own clicks.
    let background = ui.interact(paper, ui.scope_id().with("paper-drag"), Sense::drag());
    if background.drag_started() {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }

    let content_left = paper.left() + PADDING_LEFT;
    let content_width = paper.width() - PADDING_LEFT - PADDING_RIGHT;
    let mut edited = false;

    // Title.
    let title_rect = Rect::from_min_size(
        pos2(content_left, paper.top() + PADDING_TOP),
        vec2(content_width, TITLE_HEIGHT),
    );
    let title = ui.put(
        title_rect,
        TextEdit::singleline(&mut note.title)
            .id_salt("title")
            .font(theme::hand(24.0))
            .text_color(theme::INK)
            .hint_text(RichText::new("Tiêu đề").color(theme::PLACEHOLDER))
            .frame(Frame::NONE)
            .margin(Margin::ZERO)
            .desired_width(content_width),
    );
    if focus_title {
        title.request_focus();
    }
    edited |= title.changed();

    // Body: fills the space down to the footer and scrolls when long.
    let body_rect = Rect::from_min_max(
        pos2(content_left, title_rect.bottom() + 2.0),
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
                        .hint_text(RichText::new("Viết gì đó…").color(theme::PLACEHOLDER))
                        .frame(Frame::NONE)
                        .margin(Margin::ZERO)
                        .desired_width(content_width)
                        .min_size(vec2(content_width, body_rect.height())),
                );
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
    let dot_center = pos2(paper.right() - 22.0, paper.bottom() - FOOTER_HEIGHT / 2.0);
    let dot = control(
        ui,
        Rect::from_center_size(dot_center, vec2(32.0, 32.0)),
        "color-dot",
        &format!("Đổi màu giấy (đang là {})", note.color.label()),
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
        Rect::from_center_size(magnet_center, vec2(44.0, 44.0)),
        "magnet",
        "Gỡ tờ ghi chú",
    );
    paint_magnet(ui, magnet_center, colors.magnet, magnet.hovered());
    if magnet.clicked() {
        action = Some(NoteAction::Close);
    }

    NoteOutput { action, edited }
}

fn control(ui: &Ui, rect: Rect, id: &str, name: &str) -> Response {
    let response = ui
        .interact(rect, ui.scope_id().with(id), Sense::click())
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
