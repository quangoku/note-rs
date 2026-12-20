//! The bar at the top of the screen: the app's only always-visible UI.

use egui::{
    Align2, Color32, CornerRadius, CursorIcon, Pos2, Rect, Response, Role, Sense, Ui,
    ViewportCommand, WidgetInfo, pos2, vec2,
};

use super::icons::{self, Icon};
use super::tooltip::Tooltip;
use crate::commands::{self, Command};
use crate::layout::BAR_SIZE;
use crate::theme;

const PADDING: f32 = 6.0;
const GAP: f32 = 3.0;
const BUTTON: f32 = 36.0;
const PRIMARY_WIDTH: f32 = 112.0;
const DIVIDER_WIDTH: f32 = 11.0;
const COUNT_WIDTH: f32 = 92.0;
const ICON: f32 = 16.0;
/// Matches the rounding Windows gives the window's own corners.
const BUTTON_RADIUS: u8 = 6;

/// What the bar shows.
pub struct SnackbarState {
    pub note_count: usize,
    pub notes_hidden: bool,
    pub always_on_top: bool,
}

pub struct SnackbarOutput {
    /// The command of a clicked button.
    pub command: Option<Command>,
    /// The hovered button's tooltip, shown in a window of its own above
    /// the bar because the bar's window has no room for it.
    pub tooltip: Option<Tooltip>,
}

/// Draws the bar into the whole window.
pub fn show(ui: &mut Ui, state: &SnackbarState) -> SnackbarOutput {
    let bar = Rect::from_min_size(Pos2::ZERO, BAR_SIZE);
    let painter = ui.painter().clone();
    painter.rect_filled(bar, CornerRadius::ZERO, theme::BAR_FILL);

    // The bar's background moves the window; buttons added after it win
    // the clicks.
    let background = ui.interact(bar, ui.scope_id().with("bar-drag"), Sense::drag());
    if background.drag_started() {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }

    let mut x = bar.left() + PADDING;
    let mut next = |width: f32| {
        let rect = Rect::from_min_size(pos2(x, bar.center().y - BUTTON / 2.0), vec2(width, BUTTON));
        x += width + GAP;
        rect
    };

    let mut command = None;
    let mut tooltip = None;

    // Primary: new note.
    let rect = next(PRIMARY_WIDTH);
    let response = button(ui, rect, "new-note", "New note");
    let fill = if response.hovered() {
        theme::INK_HOVER
    } else {
        theme::INK
    };
    painter.rect_filled(rect, CornerRadius::same(BUTTON_RADIUS), fill);
    icons::paint(
        &painter,
        Rect::from_center_size(pos2(rect.left() + 18.0, rect.center().y), vec2(ICON, ICON)),
        Icon::Plus,
        theme::ON_INK,
        2.6,
    );
    painter.text(
        pos2(rect.left() + 31.0, rect.center().y),
        Align2::LEFT_CENTER,
        "New note",
        theme::ui_bold(13.0),
        theme::ON_INK,
    );
    track(
        &response,
        Command::NewNote,
        "Drop a new note",
        &mut command,
        &mut tooltip,
    );

    divider(ui, next(DIVIDER_WIDTH));

    // Hide / show notes.
    let (icon, label) = if state.notes_hidden {
        (Icon::EyeOff, "Show notes")
    } else {
        (Icon::Eye, "Hide notes")
    };
    let response = icon_button(ui, next(BUTTON), "toggle-notes", icon, label, false);
    track(
        &response,
        Command::ToggleNotesHidden,
        label,
        &mut command,
        &mut tooltip,
    );

    // Tidy up.
    let response = icon_button(ui, next(BUTTON), "tidy", Icon::Grid, "Tidy up notes", false);
    track(
        &response,
        Command::TidyNotes,
        "Tidy up",
        &mut command,
        &mut tooltip,
    );

    // Always on top.
    let label = if state.always_on_top {
        "Always on top · click to turn off"
    } else {
        "Always on top"
    };
    let response = icon_button(
        ui,
        next(BUTTON),
        "always-on-top",
        Icon::Pin,
        "Always on top",
        state.always_on_top,
    );
    track(
        &response,
        Command::ToggleAlwaysOnTop,
        label,
        &mut command,
        &mut tooltip,
    );

    divider(ui, next(DIVIDER_WIDTH));

    // Note count.
    let rect = next(COUNT_WIDTH);
    painter.text(
        pos2(rect.left() + 4.0, rect.center().y),
        Align2::LEFT_CENTER,
        count_label(state.note_count, state.notes_hidden),
        theme::ui(12.0),
        theme::BAR_LABEL,
    );

    // Quit.
    let response = icon_button(
        ui,
        next(BUTTON),
        "quit",
        Icon::Power,
        "Quit Fridge Note",
        false,
    );
    track(&response, Command::Quit, "Quit", &mut command, &mut tooltip);

    SnackbarOutput { command, tooltip }
}

pub fn count_label(count: usize, hidden: bool) -> String {
    let count = match count {
        0 => "No notes yet".to_owned(),
        1 => "1 note".to_owned(),
        n => format!("{n} notes"),
    };
    if hidden {
        format!("{count} · hidden")
    } else {
        count
    }
}

/// Records a click as the command and a hover as the tooltip to show,
/// with the command's shortcut appended.
fn track(
    response: &Response,
    on_click: Command,
    label: &str,
    command: &mut Option<Command>,
    tooltip: &mut Option<Tooltip>,
) {
    if response.clicked() {
        *command = Some(on_click);
    }
    if response.hovered() {
        let text = match commands::shortcut_text(&response.ctx, on_click) {
            Some(shortcut) => format!("{label} · {shortcut}"),
            None => label.to_owned(),
        };
        *tooltip = Some(Tooltip {
            anchor: response.rect,
            text,
        });
    }
}

/// An invisible clickable area with a pointing-hand cursor and a name for
/// screen readers.
fn button(ui: &Ui, rect: Rect, id: &str, name: &str) -> Response {
    let response = ui
        .interact(rect, ui.scope_id().with(id), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    response
}

fn icon_button(ui: &Ui, rect: Rect, id: &str, icon: Icon, name: &str, active: bool) -> Response {
    let response = button(ui, rect, id, name);
    let fill = if response.hovered() {
        theme::BAR_HOVER
    } else if active {
        theme::BAR_ACTIVE
    } else {
        Color32::TRANSPARENT
    };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(BUTTON_RADIUS), fill);
    icons::paint(
        painter,
        Rect::from_center_size(rect.center(), vec2(ICON, ICON)),
        icon,
        theme::INK,
        2.0,
    );
    response
}

fn divider(ui: &Ui, rect: Rect) {
    ui.painter().vline(
        rect.center().x,
        (rect.center().y - 11.0)..=(rect.center().y + 11.0),
        (1.0, theme::BAR_DIVIDER),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_fit_inside_the_bar() {
        let items = PRIMARY_WIDTH + 2.0 * DIVIDER_WIDTH + 4.0 * BUTTON + COUNT_WIDTH;
        let gaps = 7.0 * GAP;
        assert!(2.0 * PADDING + items + gaps <= BAR_SIZE.x);
    }

    #[test]
    fn count_labels() {
        assert_eq!(count_label(0, false), "No notes yet");
        assert_eq!(count_label(1, false), "1 note");
        assert_eq!(count_label(3, true), "3 notes · hidden");
    }
}
