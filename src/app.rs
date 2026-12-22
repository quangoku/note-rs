//! The app: owns the notes and settings, shows the bar (root window) and one
//! window per note, applies commands and saves changes.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use egui::{Pos2, Rect, Vec2, ViewportBuilder, ViewportCommand, ViewportId, WindowLevel};
use time::UtcOffset;

use crate::commands::{self, Command};
use crate::date_label;
use crate::layout;
use crate::model::{Note, NoteId, NoteStore, Settings};
use crate::storage::{AutoSave, NoteRepository, Snapshot};
use crate::theme;
use crate::ui::note_window::{self, NoteAction};
use crate::ui::snackbar::{self, SnackbarState};
use crate::ui::tooltip;

const SAVE_DELAY: Duration = Duration::from_millis(600);
const APP_TITLE: &str = "Fridge Note";

/// Options for the root window, which is the bar.
pub fn root_viewport() -> ViewportBuilder {
    frameless(ViewportBuilder::default().with_app_id("fridge-note"))
        .with_resizable(false)
        .with_inner_size(layout::COMPACT_BAR_SIZE)
        .with_window_level(WindowLevel::AlwaysOnTop)
}

/// Shared look of every window: no title bar, no taskbar button. Windows
/// still draws its rounded corners, outline and shadow around it.
fn frameless(builder: ViewportBuilder) -> ViewportBuilder {
    builder
        .with_title(APP_TITLE)
        .with_decorations(false)
        .with_taskbar(false)
}

pub struct FridgeNoteApp {
    store: NoteStore,
    settings: Settings,
    repository: Option<NoteRepository>,
    autosave: AutoSave,
    utc_offset: UtcOffset,
    screen: Vec2,
    bar_work_area: Option<Rect>,
    bar_collapsed: bool,
    /// Notes drawn last frame, to tell an existing window from a new one.
    open_notes: HashSet<NoteId>,
    /// New note whose text should get the keyboard focus.
    focus_text: Option<NoteId>,
}

impl FridgeNoteApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::install(&cc.egui_ctx);

        let repository = NoteRepository::in_user_data_dir();
        let snapshot = match &repository {
            Some(repo) => {
                log::info!("notes file: {}", repo.path().display());
                repo.load_or_recover()
            }
            None => {
                log::warn!("no user data folder; notes will not be saved");
                Snapshot::default()
            }
        };

        Self::from_snapshot(snapshot, repository)
    }

    fn from_snapshot(snapshot: Snapshot, repository: Option<NoteRepository>) -> Self {
        Self {
            store: NoteStore::from_notes(snapshot.notes),
            settings: snapshot.settings,
            repository,
            autosave: AutoSave::new(SAVE_DELAY),
            utc_offset: date_label::local_offset(),
            screen: layout::FALLBACK_SCREEN,
            bar_work_area: None,
            bar_collapsed: true,
            open_notes: HashSet::new(),
            focus_text: None,
        }
    }

    fn note_window_level(&self) -> WindowLevel {
        if self.settings.always_on_top {
            WindowLevel::AlwaysOnTop
        } else {
            WindowLevel::Normal
        }
    }

    // ---------------------------------------------------------------------
    // Commands

    fn apply(&mut self, command: Command, ctx: &egui::Context) {
        match command {
            Command::NewNote => self.new_note(),
            Command::ToggleToolbar => self.bar_collapsed = !self.bar_collapsed,
            Command::ToggleNotesHidden => {
                self.settings.notes_hidden = !self.settings.notes_hidden;
                self.store.mark_dirty();
            }
            Command::TidyNotes => self.tidy_notes(ctx),
            Command::ToggleAlwaysOnTop => {
                self.settings.always_on_top = !self.settings.always_on_top;
                self.store.mark_dirty();
            }
            Command::Quit => ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Close),
            Command::CloseNote(id) => {
                self.store.remove(id);
            }
            Command::CycleColor(id) => self.store.cycle_color(id),
        }
        ctx.request_repaint();
    }

    fn new_note(&mut self) {
        let position = layout::new_note_position(self.store.len(), self.screen);
        let id = self
            .store
            .create(date_label::now_unix(), [position.x, position.y]);
        self.focus_text = Some(id);
        self.settings.notes_hidden = false;
    }

    fn tidy_notes(&mut self, ctx: &egui::Context) {
        self.settings.notes_hidden = false;
        let sizes = self
            .store
            .notes()
            .iter()
            .map(|note| Vec2::from(note.size).max(layout::MIN_NOTE_SIZE));
        let positions = layout::tidy_positions(sizes, self.screen);
        for (id, position) in self.store.ids().into_iter().zip(positions) {
            self.store.set_position(id, [position.x, position.y]);
            ctx.send_viewport_cmd_to(note_viewport(id), ViewportCommand::OuterPosition(position));
        }
    }

    // ---------------------------------------------------------------------
    // Windows

    /// Dock on startup and when the usable desktop changes. Otherwise
    /// preserve a position chosen by dragging the toolbar.
    fn place_bar(&mut self, ctx: &egui::Context) -> Rect {
        if let Some(size) = ctx.input(|i| i.viewport().monitor_size) {
            self.screen = size;
        }
        let area =
            monitor_work_area(ctx).unwrap_or_else(|| Rect::from_min_size(Pos2::ZERO, self.screen));
        if self.bar_work_area != Some(area) {
            let pos = layout::bar_position(area, ctx.viewport_rect().width());
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos));
            self.bar_work_area = Some(area);
        }
        area
    }

    fn show_notes(&mut self, ctx: &egui::Context) -> Vec<Command> {
        let mut commands = Vec::new();
        let mut drawn = HashSet::new();
        if self.settings.notes_hidden {
            // Not drawing a viewport closes its window. Reopened notes start
            // from where they were last saved.
            self.open_notes.clear();
            return commands;
        }

        let now = date_label::now_unix();
        for id in self.store.ids() {
            let Some(note) = self.store.get(id) else {
                continue;
            };
            let label = date_label::created_label(note.created_at, now, self.utc_offset);
            let focus_text = self.focus_text == Some(id);
            let was_open = self.open_notes.contains(&id);

            let mut builder = frameless(ViewportBuilder::default())
                .with_resizable(true)
                .with_min_inner_size(layout::MIN_NOTE_SIZE)
                .with_window_level(self.note_window_level());
            // Only set initial geometry. Reapplying it during a native drag
            // can move or resize the window back to the previous frame.
            if !was_open {
                builder = builder
                    .with_inner_size(Vec2::from(note.size).max(layout::MIN_NOTE_SIZE))
                    .with_position(note.position);
            }

            let store = &mut self.store;
            let (shortcuts, action) =
                ctx.show_viewport_immediate(note_viewport(id), builder, |ui, _class| {
                    let ctx = ui.ctx().clone();
                    let shortcuts = commands::from_shortcuts(&ctx);

                    let mut action = None;
                    store.edit(id, |note| {
                        let output = note_window::show(ui, note, &label, focus_text);
                        action = output.action;
                        let changed = was_open && ctx.input(|i| update_geometry(note, i));
                        output.edited || changed
                    });

                    // Alt+F4 only throws away an empty note, so text is never
                    // lost by accident; the magnet removes any note.
                    if ctx.input(|i| i.viewport().close_requested()) {
                        if store.get(id).is_some_and(|note| note.is_blank()) {
                            action = Some(NoteAction::Close);
                        } else {
                            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                        }
                    }

                    (shortcuts, action)
                });

            commands.extend(shortcuts);
            commands.extend(action.map(|action| match action {
                NoteAction::Close => Command::CloseNote(id),
                NoteAction::CycleColor => Command::CycleColor(id),
            }));
            if focus_text {
                self.focus_text = None;
            }
            drawn.insert(id);
        }
        self.open_notes = drawn;
        commands
    }

    // ---------------------------------------------------------------------
    // Saving

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            settings: self.settings,
            notes: self.store.notes().to_vec(),
        }
    }

    fn save_now(&mut self) {
        let Some(repository) = &self.repository else {
            return;
        };
        if let Err(err) = repository.save(&self.snapshot()) {
            log::error!(
                "could not save notes to {}: {err}",
                repository.path().display()
            );
        }
    }

    /// Saves a short while after the last change.
    fn autosave(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        if self.store.take_dirty() {
            self.autosave.changed(now);
        }
        if self.autosave.take_due(now) {
            self.save_now();
        } else if let Some(left) = self.autosave.time_left(now) {
            ctx.request_repaint_after(left);
        }
    }
}

/// Record both dimensions and position, since dragging the top or left
/// edge changes both. Keep the normal bounds when the window is maximized.
fn update_geometry(note: &mut Note, input: &egui::InputState) -> bool {
    let viewport = input.viewport();
    if viewport.minimized == Some(true) || viewport.maximized == Some(true) {
        return false;
    }
    let previous = (note.position, note.size);
    let size = input.viewport_rect().size();
    if size.x >= layout::MIN_NOTE_SIZE.x && size.y >= layout::MIN_NOTE_SIZE.y {
        note.size = size.into();
    }
    if viewport.focused == Some(true)
        && let Some(rect) = viewport.outer_rect
    {
        note.position = rect.min.into();
    }
    (note.position, note.size) != previous
}

/// Windows reports the monitor's work area in desktop pixels, including
/// the monitor offset. egui uses logical points for viewport positions.
#[cfg(windows)]
fn monitor_work_area(ctx: &egui::Context) -> Option<Rect> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
    };

    let scale = ctx.pixels_per_point();
    let center = ctx.input(|i| i.viewport().outer_rect)?.center() * scale;
    let point = POINT {
        x: center.x.round() as i32,
        y: center.y.round() as i32,
    };
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: the point is passed by value and info is a writable
    // MONITORINFO with the size required by GetMonitorInfoW.
    unsafe {
        let monitor = MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST);
        if monitor.is_null() || GetMonitorInfoW(monitor, &mut info) == 0 {
            return None;
        }
    }
    let bounds = info.rcWork;
    Some(Rect::from_min_max(
        egui::pos2(bounds.left as f32, bounds.top as f32) / scale,
        egui::pos2(bounds.right as f32, bounds.bottom as f32) / scale,
    ))
}

#[cfg(not(windows))]
fn monitor_work_area(_ctx: &egui::Context) -> Option<Rect> {
    None
}

fn note_viewport(id: NoteId) -> ViewportId {
    ViewportId::from_hash_of(("fridge-note", id))
}

impl eframe::App for FridgeNoteApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let work_area = self.place_bar(&ctx);

        let mut commands = commands::from_shortcuts(&ctx);
        let state = SnackbarState {
            collapsed: self.bar_collapsed,
            notes_hidden: self.settings.notes_hidden,
            always_on_top: self.settings.always_on_top,
        };
        let bar = snackbar::show(ui, &state);
        commands.extend(bar.command);
        if let Some(tip) = &bar.tooltip {
            tooltip::show(&ctx, tip, work_area);
        }
        commands.extend(self.show_notes(&ctx));

        for command in commands {
            self.apply(command, &ctx);
        }
        self.autosave(&ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.store.take_dirty();
        self.save_now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{RawInput, Rect, pos2, vec2};

    #[test]
    fn toggling_note_pinning_keeps_the_snackbar_on_top() {
        assert_eq!(root_viewport().window_level, Some(WindowLevel::AlwaysOnTop));
        let ctx = egui::Context::default();
        let mut app = FridgeNoteApp::from_snapshot(Snapshot::default(), None);
        for level in [WindowLevel::Normal, WindowLevel::AlwaysOnTop] {
            let mut output = ctx.run_ui(RawInput::default(), |ui| {
                app.apply(Command::ToggleAlwaysOnTop, ui.ctx());
            });
            output.textures_delta.clear();
            assert_eq!(app.note_window_level(), level);
            assert!(
                !output.viewport_output[&ViewportId::ROOT]
                    .commands
                    .iter()
                    .any(|cmd| matches!(cmd, ViewportCommand::WindowLevel(_)))
            );
        }
    }

    #[test]
    fn resizing_from_top_left_saves_both_bounds_once() {
        let ctx = egui::Context::default();
        let mut store = NoteStore::default();
        let id = store.create(0, [100.0, 120.0]);
        store.take_dirty();
        for (maximized, dirty) in [(false, true), (false, false), (true, false)] {
            let size = if maximized {
                vec2(1920.0, 1080.0)
            } else {
                vec2(320.0, 360.0)
            };
            let mut input = RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)),
                ..Default::default()
            };
            let viewport = input.viewports.get_mut(&ViewportId::ROOT).unwrap();
            viewport.focused = Some(true);
            viewport.maximized = Some(maximized);
            viewport.outer_rect = Some(Rect::from_min_size(pos2(40.0, 60.0), size));
            let mut output = ctx.run_ui(input, |ui| {
                store.edit(id, |note| ui.input(|i| update_geometry(note, i)));
            });
            output.textures_delta.clear();
            assert_eq!(store.take_dirty(), dirty);
            let note = store.get(id).unwrap();
            assert_eq!(note.position, [40.0, 60.0]);
            assert_eq!(note.size, [320.0, 360.0]);
        }
    }
}
