//! The bar at the top of the screen: the app's only always-visible UI.

use egui::{
    Color32, CornerRadius, CursorIcon, Pos2, Rect, Response, Role, Sense, Ui, ViewportCommand,
    WidgetInfo, pos2, vec2,
};

use super::icons::{self, Icon};
use super::tooltip::Tooltip;
use crate::commands::{self, Command};
use crate::layout::{BAR_BUTTON, BAR_DIVIDER_WIDTH, BAR_GAP, BAR_PADDING, BAR_SIZE};
use crate::theme;

const ICON: f32 = 16.0;
/// Matches the rounding Windows gives the window's own corners.
const BUTTON_RADIUS: u8 = 6;

/// What the bar shows.
pub struct SnackbarState {
    pub notes_hidden: bool,
    pub always_on_top: bool,
}

pub struct SnackbarOutput {
    /// The command of a clicked button.
    pub command: Option<Command>,
    /// The hovered button's tooltip, shown in a window of its own below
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

    let mut x = bar.left() + BAR_PADDING;
    let mut next = |width: f32| {
        let rect = Rect::from_min_size(pos2(x, bar.top() + BAR_PADDING), vec2(width, BAR_BUTTON));
        x += width + BAR_GAP;
        rect
    };

    let mut command = None;
    let mut tooltip = None;

    // Primary: new note.
    let rect = next(BAR_BUTTON);
    let response = button(ui, rect, "new-note", "Create note");
    let fill = if response.hovered() {
        theme::INK_HOVER
    } else {
        theme::INK
    };
    painter.rect_filled(rect, CornerRadius::same(BUTTON_RADIUS), fill);
    icons::paint(
        &painter,
        Rect::from_center_size(rect.center(), vec2(20.0, 20.0)),
        Icon::Plus,
        theme::ON_INK,
        2.6,
    );
    track(
        &response,
        Command::NewNote,
        "Create note",
        &mut command,
        &mut tooltip,
    );

    divider(ui, next(BAR_DIVIDER_WIDTH));

    // Hide / show notes.
    let (icon, label) = if state.notes_hidden {
        (Icon::EyeOff, "Show notes")
    } else {
        (Icon::Eye, "Hide notes")
    };
    let response = icon_button(ui, next(BAR_BUTTON), "toggle-notes", icon, label, false);
    track(
        &response,
        Command::ToggleNotesHidden,
        label,
        &mut command,
        &mut tooltip,
    );

    // Tidy up.
    let response = icon_button(
        ui,
        next(BAR_BUTTON),
        "tidy",
        Icon::Grid,
        "Tidy up notes",
        false,
    );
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
        next(BAR_BUTTON),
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

    divider(ui, next(BAR_DIVIDER_WIDTH));

    // Quit.
    let response = icon_button(
        ui,
        next(BAR_BUTTON),
        "quit",
        Icon::Power,
        "Quit Fridge Note",
        false,
    );
    track(&response, Command::Quit, "Quit", &mut command, &mut tooltip);

    SnackbarOutput { command, tooltip }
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
        .interact(rect, ui.scope_id().with(id), Sense::click_and_drag())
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
    fn icon_buttons_trigger_their_commands_without_dragging_the_bar() {
        use egui::{Event, PointerButton, RawInput, ViewportId};
        let ctx = egui::Context::default();
        let state = SnackbarState {
            notes_hidden: false,
            always_on_top: true,
        };
        let frame = |events| {
            let mut command = None;
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, BAR_SIZE)),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| command = show(ui, &state).command);
            output.textures_delta.clear();
            assert!(
                !output
                    .shapes
                    .iter()
                    .any(|s| matches!(s.shape, egui::Shape::Text(_)))
            );
            assert!(
                !output.viewport_output[&ViewportId::ROOT]
                    .commands
                    .contains(&ViewportCommand::StartDrag)
            );
            command
        };
        frame(vec![]);
        for (x, expected) in [
            (24.0, Command::NewNote),
            (77.0, Command::ToggleNotesHidden),
            (116.0, Command::TidyNotes),
            (155.0, Command::ToggleAlwaysOnTop),
            (208.0, Command::Quit),
        ] {
            let pos = pos2(x, BAR_SIZE.y / 2.0);
            let button = |pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame(vec![Event::PointerMoved(pos), button(true)]);
            assert_eq!(frame(vec![button(false)]), Some(expected));
        }
    }
}
