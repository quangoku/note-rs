//! The app: owns the notes and settings, shows the bar (root window) and one
//! window per note, applies commands and saves changes.

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use egui::{Pos2, Vec2, ViewportBuilder, ViewportCommand, ViewportId, WindowLevel, pos2};
use time::UtcOffset;

use crate::commands::{self, Command};
use crate::date_label;
use crate::layout;
use crate::model::{NoteId, NoteStore, Settings};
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
        .with_inner_size(layout::BAR_SIZE)
        .with_window_level(WindowLevel::AlwaysOnTop)
}

/// Shared look of every window: no title bar, no taskbar button. Windows
/// still draws its rounded corners, outline and shadow around it.
fn frameless(builder: ViewportBuilder) -> ViewportBuilder {
    builder
        .with_title(APP_TITLE)
        .with_decorations(false)
        .with_resizable(false)
        .with_taskbar(false)
}

pub struct FridgeNoteApp {
    store: NoteStore,
    settings: Settings,
    repository: Option<NoteRepository>,
    autosave: AutoSave,
    utc_offset: UtcOffset,
    screen: Vec2,
    bar_placed: bool,
    /// Position each note window is opened at. Changes only when the app
    /// moves a note (tidy up); a drag by the user moves the window itself.
    anchors: HashMap<NoteId, Pos2>,
    /// Notes drawn last frame, to tell an existing window from a new one.
    open_notes: HashSet<NoteId>,
    /// New note whose title should get the keyboard focus.
    focus_title: Option<NoteId>,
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

        let anchors = snapshot
            .notes
            .iter()
            .map(|note| (note.id, pos2(note.position[0], note.position[1])))
            .collect();

        Self {
            store: NoteStore::from_notes(snapshot.notes),
            settings: snapshot.settings,
            repository,
            autosave: AutoSave::new(SAVE_DELAY),
            utc_offset: date_label::local_offset(),
            screen: layout::FALLBACK_SCREEN,
            bar_placed: false,
            anchors,
            open_notes: HashSet::new(),
            focus_title: None,
        }
    }

    fn window_level(&self) -> WindowLevel {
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
            Command::ToggleNotesHidden => {
                self.settings.notes_hidden = !self.settings.notes_hidden;
                self.store.mark_dirty();
            }
            Command::TidyNotes => self.tidy_notes(ctx),
            Command::ToggleAlwaysOnTop => {
                self.settings.always_on_top = !self.settings.always_on_top;
                self.store.mark_dirty();
                // Note windows pick the level up from their builder.
                ctx.send_viewport_cmd_to(
                    ViewportId::ROOT,
                    ViewportCommand::WindowLevel(self.window_level()),
                );
            }
            Command::Quit => ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Close),
            Command::CloseNote(id) => {
                self.store.remove(id);
                self.anchors.remove(&id);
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
        self.anchors.insert(id, position);
        self.focus_title = Some(id);
        self.settings.notes_hidden = false;
    }

    fn tidy_notes(&mut self, ctx: &egui::Context) {
        self.settings.notes_hidden = false;
        let ids = self.store.ids();
        for (id, position) in ids
            .into_iter()
            .zip(layout::tidy_positions(self.store.len(), self.screen))
        {
            self.store.set_position(id, [position.x, position.y]);
            self.anchors.insert(id, position);
            // Explicit move: the anchor may already equal this spot while
            // the window was dragged elsewhere.
            ctx.send_viewport_cmd_to(note_viewport(id), ViewportCommand::OuterPosition(position));
        }
    }

    // ---------------------------------------------------------------------
    // Windows

    /// Keeps the screen size current and puts the bar at the bottom centre
    /// once that size is known.
    fn place_bar(&mut self, ctx: &egui::Context) {
        if let Some(size) = ctx.input(|i| i.viewport().monitor_size) {
            self.screen = size;
        }
        if !self.bar_placed && ctx.input(|i| i.viewport().monitor_size.is_some()) {
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(layout::bar_position(
                self.screen,
            )));
            self.bar_placed = true;
        }
    }

    fn show_notes(&mut self, ctx: &egui::Context) -> Vec<Command> {
        let mut commands = Vec::new();
        let mut drawn = HashSet::new();
        if self.settings.notes_hidden {
            // Not drawing a viewport closes its window. Reopened notes start
            // from where they were last saved.
            self.anchors.clear();
            self.open_notes.clear();
            return commands;
        }

        let now = date_label::now_unix();
        for id in self.store.ids() {
            let Some(note) = self.store.get(id) else {
                continue;
            };
            let anchor = *self
                .anchors
                .entry(id)
                .or_insert_with(|| pos2(note.position[0], note.position[1]));
            let label = date_label::created_label(note.created_at, now, self.utc_offset);
            let focus_title = self.focus_title == Some(id);
            let was_open = self.open_notes.contains(&id);

            let builder = frameless(ViewportBuilder::default())
                .with_inner_size(layout::NOTE_SIZE)
                .with_position(anchor)
                .with_window_level(self.window_level());

            let store = &mut self.store;
            let (shortcuts, action, moved_to) =
                ctx.show_viewport_immediate(note_viewport(id), builder, |ui, _class| {
                    let ctx = ui.ctx().clone();
                    let shortcuts = commands::from_shortcuts(&ctx);

                    let mut action = None;
                    store.edit(id, |note| {
                        let output = note_window::show(ui, note, &label, focus_title);
                        action = output.action;
                        output.edited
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

                    // A focused window that is not where the note says has
                    // been dragged by the user.
                    let moved_to = ctx.input(|i| {
                        let viewport = i.viewport();
                        (was_open && viewport.focused == Some(true))
                            .then_some(viewport.outer_rect)
                            .flatten()
                            .map(|rect| rect.min)
                    });
                    (shortcuts, action, moved_to)
                });

            commands.extend(shortcuts);
            commands.extend(action.map(|action| match action {
                NoteAction::Close => Command::CloseNote(id),
                NoteAction::CycleColor => Command::CycleColor(id),
            }));
            if let Some(pos) = moved_to {
                self.store.set_position(id, [pos.x, pos.y]);
            }
            if focus_title {
                self.focus_title = None;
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

fn note_viewport(id: NoteId) -> ViewportId {
    ViewportId::from_hash_of(("fridge-note", id))
}

impl eframe::App for FridgeNoteApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.place_bar(&ctx);

        let mut commands = commands::from_shortcuts(&ctx);
        let state = SnackbarState {
            note_count: self.store.len(),
            notes_hidden: self.settings.notes_hidden,
            always_on_top: self.settings.always_on_top,
        };
        let bar = snackbar::show(ui, &state);
        commands.extend(bar.command);
        if let Some(tip) = &bar.tooltip {
            tooltip::show(&ctx, tip);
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
