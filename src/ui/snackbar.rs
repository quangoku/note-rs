//! The toolbar opens to the left of the stationary create button.

use std::time::Duration;

use egui::{
    Color32, CornerRadius, CursorIcon, Rect, Response, Role, Sense, Ui, UiBuilder, ViewportCommand,
    WidgetInfo, pos2, vec2,
};

use super::icons::{self, Icon};
use super::tooltip::Tooltip;
use crate::commands::{self, Command};
use crate::layout::{
    BAR_BUTTON, BAR_DIVIDER_WIDTH, BAR_GAP, BAR_PADDING, BAR_SIZE, COMPACT_BAR_WIDTH,
};
use crate::theme;

const ICON: f32 = 16.0;
const ANIMATION_SECONDS: f32 = 0.24;

const HOVER_SECONDS: f64 = 0.2;
const LEAVE_SECONDS: f64 = 0.12;
/// Matches the rounding Windows gives the window's own corners.
const BUTTON_RADIUS: u8 = 6;

/// What the bar shows.
pub struct SnackbarState {
    pub collapsed: bool,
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
    let open = ui.ctx().animate_bool_with_time_and_easing(
        ui.scope_id().with("bar-expanded"),
        !state.collapsed,
        ANIMATION_SECONDS,
        egui::emath::easing::quadratic_in_out,
    );
    // Resize the native window as well so the hidden area passes clicks
    // through to the desktop. Move its left edge by the same amount.
    let width = egui::lerp(COMPACT_BAR_WIDTH..=BAR_SIZE.x, open).round();
    let bar = ui.ctx().viewport_rect();
    if (bar.width() - width).abs() > 0.5 {
        if let Some(outer) = ui.input(|i| i.viewport().outer_rect) {
            let scale = ui.ctx().pixels_per_point();
            let rounded_width = (width * scale).round() / scale;
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::OuterPosition(pos2(
                    outer.right() - rounded_width,
                    outer.top(),
                )));
        }
        ui.ctx()
            .send_viewport_cmd(ViewportCommand::InnerSize(vec2(width, BAR_SIZE.y)));
    }
    let painter = ui.painter().clone();
    painter.rect_filled(bar, CornerRadius::ZERO, theme::BAR_FILL);

    // The bar's background moves the window; buttons added after it win
    // the clicks.
    let background = ui.interact(bar, ui.scope_id().with("bar-drag"), Sense::drag());
    if background.drag_started_by(egui::PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }

    let mut command = None;
    let mut tooltip = None;

    // Primary: new note.
    let rect = Rect::from_min_size(
        bar.right_top() + vec2(-BAR_PADDING - BAR_BUTTON, BAR_PADDING),
        vec2(BAR_BUTTON, BAR_BUTTON),
    );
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

    if toggle_requested(&response, state.collapsed, open) {
        return SnackbarOutput {
            command: Some(Command::ToggleToolbar),
            tooltip: None,
        };
    }
    if open < 1.0 || state.collapsed {
        tooltip = None;
    }
    if open == 0.0 {
        return SnackbarOutput { command, tooltip };
    }

    // Slide and fade the secondary controls behind the fixed plus button.
    // Keep them inert until they have reached their final positions.
    let mut controls = ui.new_child(UiBuilder::new().id_salt("bar-controls"));
    let ui = &mut controls;
    ui.shrink_clip_rect(Rect::from_min_max(
        bar.min,
        pos2(bar.right() - COMPACT_BAR_WIDTH, bar.bottom()),
    ));
    if open < 1.0 || state.collapsed {
        ui.disable();
        ui.set_opacity(open);
    }
    let mut x = rect.left() - BAR_GAP + (1.0 - open) * 20.0;
    let mut next = |width: f32| {
        let item = Rect::from_min_size(pos2(x - width, rect.top()), vec2(width, BAR_BUTTON));
        x -= width + BAR_GAP;
        item
    };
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

    // Pin notes above other windows.
    let label = if state.always_on_top {
        "Unpin notes"
    } else {
        "Keep notes on top"
    };
    let response = icon_button(
        ui,
        next(BAR_BUTTON),
        "always-on-top",
        Icon::Pin,
        label,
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

#[derive(Clone, Copy, Default)]
enum BarHover {
    #[default]
    Idle,
    Waiting {
        at: egui::Pos2,
        deadline: f64,
    },
    Clicked,
    Inside,
    Leaving(f64),
}

/// Dwell on the plus to open. Once open, the entire window (including
/// dividers and padding) counts as inside. Brief exits don't interrupt a click.
fn toggle_requested(plus: &Response, collapsed: bool, open: f32) -> bool {
    use BarHover::*;
    let ctx = &plus.ctx;
    let id = plus.id.with("bar-hover");
    let (now, inside) = ctx.input(|i| {
        let inside = i
            .pointer
            .hover_pos()
            .is_some_and(|p| i.viewport_rect().contains(p));
        (i.time, inside || i.pointer.any_down())
    });
    let pointer = plus.hover_pos();
    let pressed = plus.clicked() || plus.is_pointer_button_down_on();
    let state = ctx.data_mut(|data| {
        let hover = data.get_temp_mut_or_default::<BarHover>(id);
        *hover = if !collapsed {
            match *hover {
                _ if inside => Inside,
                // When opened from the keyboard, wait for the pointer to enter.
                Idle | Leaving(_) => *hover,
                _ => Leaving(now + LEAVE_SECONDS),
            }
        } else if let Some(pos) = pointer
            && open == 0.0
        {
            match *hover {
                _ if pressed => Clicked,
                Clicked => Clicked,
                Waiting { at, .. } if at.distance(pos) <= 1.0 => *hover,
                _ => Waiting {
                    at: pos,
                    deadline: now + HOVER_SECONDS,
                },
            }
        } else {
            Idle
        };
        *hover
    });
    if collapsed && plus.secondary_clicked() {
        return true;
    }
    if let Waiting { deadline, .. } | Leaving(deadline) = state {
        if now >= deadline {
            return true;
        }
        ctx.request_repaint_after(Duration::from_secs_f64(deadline - now));
    }
    false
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
    use egui::{Event, PointerButton, Pos2, RawInput, ViewportId};

    struct TestBar {
        ctx: egui::Context,
        time: f64,
        width: f32,
    }

    impl TestBar {
        fn new(width: f32) -> Self {
            Self {
                ctx: egui::Context::default(),
                time: 0.0,
                width,
            }
        }

        fn frame(&mut self, collapsed: bool, events: Vec<Event>) -> Option<Command> {
            let state = SnackbarState {
                collapsed,
                notes_hidden: false,
                always_on_top: true,
            };
            self.time += 1.0 / 60.0;
            let mut command = None;
            let mut input = RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    vec2(self.width, BAR_SIZE.y),
                )),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let mut origin = pos2(1908.0 - self.width, 980.0);
            input
                .viewports
                .get_mut(&ViewportId::ROOT)
                .unwrap()
                .outer_rect = Some(Rect::from_min_size(origin, vec2(self.width, BAR_SIZE.y)));
            let mut output = self
                .ctx
                .run_ui(input, |ui| command = show(ui, &state).command);
            output.textures_delta.clear();
            assert!(
                !output
                    .shapes
                    .iter()
                    .any(|s| matches!(s.shape, egui::Shape::Text(_)))
            );
            for cmd in &output.viewport_output[&ViewportId::ROOT].commands {
                assert_ne!(*cmd, ViewportCommand::StartDrag);
                if let ViewportCommand::OuterPosition(pos) = cmd {
                    origin = *pos;
                }
                if let ViewportCommand::InnerSize(size) = cmd {
                    assert_eq!(size.y, BAR_SIZE.y);
                    self.width = size.x;
                }
            }
            assert_eq!(origin + vec2(self.width, 0.0), pos2(1908.0, 980.0));
            command
        }

        fn click(&mut self, collapsed: bool, x: f32, button: PointerButton) -> Option<Command> {
            let pos = pos2(x, BAR_SIZE.y / 2.0);
            let event = |pressed| Event::PointerButton {
                pos,
                button,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            self.frame(collapsed, vec![Event::PointerMoved(pos), event(true)]);
            self.frame(collapsed, vec![event(false)])
        }
    }

    #[test]
    fn icon_buttons_trigger_their_commands_without_dragging_the_bar() {
        let mut bar = TestBar::new(BAR_SIZE.x);
        bar.frame(false, vec![]);
        for (x, expected) in [
            (208.0, Command::NewNote),
            (155.0, Command::ToggleNotesHidden),
            (116.0, Command::TidyNotes),
            (77.0, Command::ToggleAlwaysOnTop),
            (24.0, Command::Quit),
        ] {
            assert_eq!(bar.click(false, x, PointerButton::Primary), Some(expected));
        }
    }

    #[test]
    fn toolbar_animates_both_ways_and_compact_click_does_not_expand() {
        let mut bar = TestBar::new(BAR_SIZE.x);
        bar.frame(false, vec![]);
        for collapsed in [true, false] {
            let mut steps = 0;
            for _ in 0..20 {
                let before = bar.width;
                assert_eq!(bar.frame(collapsed, vec![]), None);
                if bar.width != before {
                    assert_eq!(bar.width < before, collapsed);
                    steps += 1;
                }
            }
            assert!(steps > 5);
            if collapsed {
                assert_eq!(bar.width, COMPACT_BAR_WIDTH);
                assert_eq!(
                    bar.click(true, 24.0, PointerButton::Primary),
                    Some(Command::NewNote)
                );
                bar.time += 1.0;
                assert_eq!(bar.frame(true, vec![]), None);
                bar.frame(true, vec![Event::PointerGone]);
                assert_eq!(
                    bar.frame(true, vec![Event::PointerMoved(pos2(24.0, 24.0))]),
                    None
                );
                bar.time += HOVER_SECONDS;
                assert_eq!(bar.frame(true, vec![]), Some(Command::ToggleToolbar));
            } else {
                assert_eq!(bar.width, BAR_SIZE.x);
            }
        }
    }

    #[test]
    fn pointer_must_pause_on_plus_and_leave_the_entire_bar_to_close() {
        let mut bar = TestBar::new(COMPACT_BAR_WIDTH);
        bar.frame(true, vec![]);
        let moved = |x| vec![Event::PointerMoved(pos2(x, 24.0))];
        assert_eq!(bar.frame(true, moved(12.0)), None);
        bar.time += 0.35;
        assert_eq!(bar.frame(true, moved(24.0)), None);
        bar.time += HOVER_SECONDS / 2.0;
        assert_eq!(bar.frame(true, vec![]), None);
        bar.time += HOVER_SECONDS / 2.0;
        assert_eq!(bar.frame(true, vec![]), Some(Command::ToggleToolbar));
        for _ in 0..20 {
            let x = bar.width - 24.0;
            assert_eq!(bar.frame(false, moved(x)), None);
        }
        assert_eq!(bar.width, BAR_SIZE.x);
        for x in [181.0, 155.0, 116.0, 77.0, 6.0] {
            bar.time += 0.25;
            assert_eq!(bar.frame(false, moved(x)), None);
        }
        assert_eq!(bar.frame(false, vec![Event::PointerGone]), None);
        assert_eq!(bar.frame(false, moved(77.0)), None);
        bar.time += 0.25;
        assert_eq!(bar.frame(false, vec![]), None);
        assert_eq!(bar.frame(false, vec![Event::PointerGone]), None);
        bar.time += LEAVE_SECONDS;
        assert_eq!(bar.frame(false, vec![]), Some(Command::ToggleToolbar));
    }

    #[test]
    fn secondary_click_expands_immediately() {
        let mut bar = TestBar::new(COMPACT_BAR_WIDTH);
        bar.frame(true, vec![]);
        assert_eq!(
            bar.click(true, 24.0, PointerButton::Secondary),
            Some(Command::ToggleToolbar)
        );
    }
}
