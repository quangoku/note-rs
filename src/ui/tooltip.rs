//! Labels open in their own window above the toolbar.

use egui::{
    Align2, Context, CornerRadius, Pos2, Rect, ViewportBuilder, ViewportId, WindowLevel, pos2, vec2,
};

use crate::layout::TOOLTIP_GAP;
use crate::theme;

const PADDING: egui::Vec2 = vec2(10.0, 6.0);
const FONT_SIZE: f32 = 12.0;

/// What to show and where, in the bar window's coordinates.
#[derive(Debug, Clone, PartialEq)]
pub struct Tooltip {
    pub anchor: Rect,
    pub text: String,
}

/// Opens or updates the tooltip window. Call it from the bar's window every
/// frame the tooltip should show; egui closes it on the first frame it is
/// not called.
pub fn show(ctx: &Context, tip: &Tooltip, work_area: Rect) {
    let Some(bar) = ctx.input(|i| i.viewport().outer_rect) else {
        return; // the bar's place on screen is not known yet
    };
    let text_size = ctx
        .fonts_mut(|fonts| {
            fonts.layout_no_wrap(tip.text.clone(), theme::ui(FONT_SIZE), theme::ON_INK)
        })
        .size();
    let size = (text_size + 2.0 * PADDING).ceil();
    let position = place(bar, tip.anchor, size, work_area);

    let builder = ViewportBuilder::default()
        .with_title(tip.text.clone())
        .with_decorations(false)
        .with_resizable(false)
        .with_taskbar(false)
        // Keeps the keyboard and focus with whatever the user was using.
        .with_active(false)
        .with_window_level(WindowLevel::AlwaysOnTop)
        .with_inner_size(size)
        .with_position(position);

    ctx.show_viewport_immediate(
        ViewportId::from_hash_of("fridge-note-tooltip"),
        builder,
        |ui, _class| {
            let rect = Rect::from_min_size(Pos2::ZERO, size);
            let painter = ui.painter();
            painter.rect_filled(rect, CornerRadius::ZERO, theme::INK);
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                &tip.text,
                theme::ui(FONT_SIZE),
                theme::ON_INK,
            );
        },
    );
}

fn place(bar: Rect, anchor: Rect, size: egui::Vec2, area: Rect) -> Pos2 {
    let x = bar.left() + anchor.center().x - size.x / 2.0;
    let above = bar.top() - TOOLTIP_GAP - size.y;
    let y = if above >= area.top() {
        above
    } else {
        bar.bottom() + TOOLTIP_GAP
    };
    pos2(x, y).min(area.max - size).max(area.min)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_on_screen_at_either_edge() {
        let area = Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 720.0));
        let bar = Rect::from_min_size(pos2(500.0, 12.0), crate::layout::BAR_SIZE);
        let anchor = Rect::from_min_size(pos2(100.0, 6.0), vec2(36.0, 36.0));
        let size = vec2(80.0, 24.0);
        let at = place(bar, anchor, size, area);
        assert_eq!(at.x + size.x / 2.0, 500.0 + anchor.center().x);
        assert_eq!(at.y, bar.max.y + TOOLTIP_GAP);
        let small = Rect::from_min_size(pos2(1220.0, 660.0), crate::layout::COMPACT_BAR_SIZE);
        let at = place(
            small,
            Rect::from_min_size(Pos2::ZERO, small.size()),
            size,
            area,
        );
        assert_eq!(at.x + size.x, area.right());
        assert_eq!(at.y + size.y + TOOLTIP_GAP, small.top());
    }
}
