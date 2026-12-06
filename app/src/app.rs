use crate::log_categories::LogCategory;
use crate::misc::fps_counter::FpsCounter;
use chrono;
use chrono::{Duration, TimeDelta};
use egui::RawInput;
use egui_logger::{EguiLogger, TimeFormat, TimePrecision};
use std::ops::Div;

/// MyApp exists for clean program structure.
//
// NOTE: If any fields or sub-fields are renamed, they must set `#[serde(alias = "old_field_name")]`
//   or handled in a custom
#[derive(serde::Deserialize, serde::Serialize)]
pub struct MyApp {
    pub(crate) state: MyAppState,
    // TODO: An identifier for when this struct was created. Needed if you want to support a new binary loading old/incompatible saves.
    // TODO: Add functions for migrating from older states to newer states. For example, moving values from old fields to new ones.
    // TODO: Look up the rules for how RON files are loaded when unexpected fields are found. Is that whole field cleared?
    version: u64,
}

/// The central struct that holds almost all state. egui has some UI state that it manages and we don't touch.
#[derive(serde::Deserialize, serde::Serialize, Clone)]
#[serde(default)] // if we add new fields, give them default values when deserializing old state
pub struct MyAppState {
    pub state: GameState,
    pub ui: UiState,
    pub tick: TickState,
    #[serde(skip)]
    pub session: SessionState,

    pub logger: EguiLogger,
}
#[derive(serde::Deserialize, serde::Serialize, Clone)]
pub struct UiState {
    window_name: String,
    pub(crate) is_fullscreen: bool,

    pub current_layout_name: String,
}

/// A grab bag of variables that don't need to be saved between sessions. A session refers to running the game binary.
/// This is a lot of temporary UI state that is only used in a single UI.
#[derive(Default, Clone)]
pub struct SessionState {
    /// Whether to show the window for importing save data.
    pub show_import_dialog: bool,
    /// Whether to grab focus onto the save import textbox. This is expected to
    /// be set to true when show_import_dialog is first set to true. Once focus has been
    /// moved it must be set to false so that it doesn't permanently grab focus.
    pub focus_import_dialog: bool,
    pub import_text_buffer: String,

    // The option to clear all in-memory state is only needed for debug builds.
    #[cfg(debug_assertions)]
    pub show_clear_confirmation: bool,

    pub license_search_query: String,
    pub fps_counter: FpsCounter,
    /// When the save file was last attempted to be backed up to a `.bak` file.
    /// This should arguably be part of `MyApp`, but there isn't other
    /// sessionized data there, so this seems cleaner.
    /// Autosaves happen regularly (every 15s as of 2025-08), but it's important
    /// to make a backup of the save in order to prevent total loss if the
    /// savefile were somehow corrupted.
    pub latest_backup_tick: u128,

    pub save: SavingState,
}

/// Variables related to saving the game.
#[derive(Clone, Default)]
pub struct SavingState {
    /// Setting this to true triggers egui to save the game on the next tick.
    /// This value will then be set to false.
    pub needs_save: bool,
    /// When the game was most recently saved. This is initialized to the current time when
    /// a game is first loaded from file.
    pub latest_save_time: chrono::DateTime<chrono::Local>,
    /// The error message for the latest failed save attempt. This is cleared when a save succeeds.
    pub latest_save_error: Option<String>,
}

#[derive(serde::Deserialize, serde::Serialize, Clone)]
pub struct TickState {
    /// When the last save or autosave occurred, to ensure autosaves don't happen too quickly.
    /// TODO: Use this or remove it.
    latest_save_time: chrono::DateTime<chrono::Local>,
    /// The timestamp when `update` was most recently called.
    last_update_time: chrono::DateTime<chrono::Local>,
    /// The duration between calls to `update` that has not yet been used for game ticks.
    accumulated_delta_time: Duration,

    /// The total duration of time that this application has been active for.
    pub time_elapsed_total: Duration,

    /// The duration between game ticks. This is often easier to think about as ticks per second.
    /// To use ticks per second, set this value by doing "1 second / desired_ticks_per_second" like:
    /// TimeDelta::new(1, 0).unwrap().div(100)
    pub target_tick_interval: TimeDelta,
    /// ticks_active is whether the game should progress. UI actions are still possible. This is meant for debugging.
    pub ticks_active: bool,
    /// The total number of game ticks that have been processed, which includes bonus ticks.
    pub ticks_processed_total: u128,
    /// The number of game ticks that have been processed since the last reset, including bonus ticks.
    pub ticks_processed_current_loop: u128,
}
impl TickState {
    pub fn on_reset(&mut self) {
        self.ticks_processed_current_loop = 0;
    }
}

use crate::pong::PongGame;

#[derive(serde::Deserialize, serde::Serialize, Clone)]
pub struct GameState {
    pub counter: i32,
    #[serde(skip)]
    pub games: Vec<PongGame>,
    #[serde(skip)]
    pub grid_cols: usize,
    #[serde(skip)]
    pub grid_rows: usize,
}
impl Default for GameState {
    fn default() -> Self {
        Self {
            counter: 2,
            games: Vec::new(),
            grid_cols: 0,
            grid_rows: 0,
        }
    }
}

impl Default for MyAppState {
    fn default() -> Self {
        // Initialize the logger
        let mut logger = EguiLogger::new();
        logger.show_categories = false;
        logger.show_level = false;
        logger.time_format = TimeFormat::LocalTime;
        logger.time_precision = TimePrecision::Seconds;

        // Hide the Settings and Input to begin. The fewer UI elements we start with, the better.
        // There is also no immediate need for being able to enter text.
        logger.show_settings = false;
        logger.show_input_area = false;

        logger.log_info(LogCategory::UNKNOWN, "-----------------------");
        Self {
            state: GameState::default(),
            ui: UiState {
                window_name: "autopong".to_owned(),
                is_fullscreen: false,
                current_layout_name: "Default".to_string(),
            },
            tick: TickState {
                latest_save_time: chrono::Local::now(),
                last_update_time: Default::default(),
                accumulated_delta_time: Default::default(),
                time_elapsed_total: Default::default(),
                target_tick_interval: TimeDelta::new(1, 0).unwrap().div(100), // Aim for 100 ticks per second.
                ticks_active: true,
                ticks_processed_total: 0,
                ticks_processed_current_loop: 0,
            },
            session: {
                let mut sess = SessionState::default();
                sess.save.latest_save_time = chrono::Local::now();
                sess
            },
            logger,
        }
    }
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            state: MyAppState::default(),
            version: 0,
        }
    }
}

impl MyApp {
    /// Called once before the first frame.
    #[must_use]
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // This is where you can customize the look and feel of egui using
        // `cc.egui_ctx.set_visuals` and `cc.egui_ctx.set_fonts`.

        // NOTE: Consider using a custom font. This may not be trivial because:
        //  1. The font might not support all characters, such as a right-facing arrow used
        //     in the egui_logger's filter menu. https://github.com/emilk/egui/issues/3529
        //  2. Widget sizes might need to be adjusted.
        Self::setup_fonts(cc);

        MyApp::default()
    }

    /// If enough ticks have elapsed, attempt to copy the current save file to a backup file.
    ///
    /// WARNING: Backup saves are only supported on Desktop, since there just isn't an obvious place to put them in Web storage.
    /// This function is expected to be called from `MyApp::update`. Note that it doesn't get called
    /// from `MyApp::save` since that would only let it happen when autosave happens.
    fn maybe_backup_save_file(&mut self) {
        // Return early on Web.
        #[cfg(target_arch = "wasm32")]
        return;

        // Explicitly specify not wasm32 to satisfy `eframe::storage_dir`.
        #[cfg(not(target_arch = "wasm32"))]
        if self.state.tick.ticks_processed_total - self.state.session.latest_backup_tick
            >= crate::BACKUP_SAVE_TICK_INTERVAL
        {
            use eframe::storage_dir;
            if let Some(save_dir) = storage_dir(crate::SAVE_DIR) {
                // Set the latest backup tick regardless of whether backups succeeded or failed.
                // If it failed, trying again in the next tick would probably also fail, and would
                // get into a bad state of repeatedly trying to write to disk.
                self.state.session.latest_backup_tick = self.state.tick.ticks_processed_total;

                // Create backup with timestamp prefix
                let timestamp = chrono::Local::now().format("%Y-%m-%d_%H-%M-%S");
                let backup_name = format!("{}_{}.bak", timestamp, crate::SAVE_FILE);
                let save_path = save_dir.join(crate::SAVE_FILE);
                let backup_path = save_path.with_file_name(backup_name);

                match std::fs::copy(save_path.clone(), backup_path.clone()) {
                    Ok(_) => {
                        self.state.logger.log_debug(
                            [LogCategory::Debug],
                            format!(
                                "Completed savegame backup from {save_path:?} to {backup_path:?}",
                            ),
                        );
                    }
                    Err(error) => self.state.logger.log_error(
                        [LogCategory::Debug],
                        format!(
                            "Attempted to back up savegame from {save_path:?} to {backup_path:?} but got error: {error}",
                        ),
                    ),
                }
            }
        }
    }
}

/// https://docs.rs/eframe/latest/eframe/trait.App.html
impl eframe::App for MyApp {
    /// Called each time the UI needs repainting, which may be many times per second.
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.maybe_backup_save_file();
        self.handle_keyboard_shortcuts(ctx);

        egui::CentralPanel::default().show(ctx, |ui| {
            self.state.show_center_panel(ui);
        });

        // Always request repainting to ensure that the UI stays up to date.
        // Without this, it only updates the UI if the mouse moves.
        ctx.request_repaint();
        self.state.update(ctx);
    }

    /// Called on shutdown, and at regular intervals (based on [`Self::auto_save_interval`].
    fn save(&mut self, _storage: &mut dyn eframe::Storage) {}
    /// Time between automatic calls to Self::save
    fn auto_save_interval(&self) -> std::time::Duration {
        std::time::Duration::from_secs(15)
    }
    fn persist_egui_memory(&self) -> bool {
        false
    }

    fn raw_input_hook(&mut self, _ctx: &egui::Context, _raw_input: &mut RawInput) {}
}

use egui::{Color32, Rect, Vec2};

impl MyAppState {
    pub(crate) fn show_center_panel(&mut self, ui: &mut egui::Ui) {
        // Let's get the available space to calculate our grid
        let available_size = ui.available_size();

        let min_game_width = 300.0;
        let min_game_height = 200.0;

        let mut cols = (available_size.x / min_game_width).floor() as usize;
        let mut rows = (available_size.y / min_game_height).floor() as usize;

        // Ensure at least 1x1 grid if space is really small
        if cols == 0 {
            cols = 1;
        }
        if rows == 0 {
            rows = 1;
        }

        // Check if the grid size has changed
        if self.state.grid_cols != cols || self.state.grid_rows != rows {
            self.state.grid_cols = cols;
            self.state.grid_rows = rows;
            let total_games = cols * rows;
            self.state.games.resize_with(total_games, PongGame::new);
        }

        // Distribute the remaining space equally among all games
        let cell_width = available_size.x / cols as f32;
        let cell_height = available_size.y / rows as f32;

        let (rect, _response) = ui.allocate_exact_size(available_size, egui::Sense::hover());

        // Render games
        for row in 0..rows {
            for col in 0..cols {
                let index = row * cols + col;
                if let Some(game) = self.state.games.get(index) {
                    let top_left = rect.min + Vec2::new(col as f32 * cell_width, row as f32 * cell_height);
                    let game_rect = Rect::from_min_size(top_left, Vec2::new(cell_width, cell_height));

                    // Add a small margin between games
                    let padded_rect = game_rect.shrink(2.0);

                    // Call the render function on the pong game
                    game.render(ui, padded_rect);

                    // Draw a border
                    ui.painter().rect_stroke(
                        padded_rect,
                        0.0,
                        egui::Stroke::new(1.0, Color32::from_gray(50)),
                        egui::StrokeKind::Inside,
                    );
                }
            }
        }
    }
}

impl MyAppState {
    const MAX_TICKS_PER_UPDATE: i32 = 50;

    /// Called each time the UI needs repainting, which may be many times per second.
    /// Note that this is related to game ticks, but is not the same. It is called `update`
    /// for consistency with `eframe::App::update`, which calls this method.
    ///
    /// Ticks need to be separate from UI updates because otherwise the game would run
    /// faster for people with better computers.
    ///
    /// Game ticks are executed from within this method (see `MyApp::tick()`) but the method may be
    /// called 0 to MAX_TICKS_PER_UPDATE times, where the upper limit is to prevent noticeable UI lag.
    pub fn update(&mut self, ctx: &egui::Context) {
        let current_time = chrono::Local::now();
        // Cap the delta time to account for the game being saved and loaded, or system time being
        // changed intentionally.
        let delta_time = current_time
            .signed_duration_since(self.tick.last_update_time)
            .min(Duration::milliseconds(100))
            .max(Duration::default());
        self.tick.last_update_time = current_time;
        self.tick.accumulated_delta_time += delta_time;
        self.tick.time_elapsed_total += delta_time;

        let mut ticks_to_process: i32 = 0;
        if self.tick.ticks_active {
            while self.tick.accumulated_delta_time >= self.tick.target_tick_interval {
                ticks_to_process += 1;
                self.tick.accumulated_delta_time -= self.tick.target_tick_interval;

                // Safety cap: if the accumulated time is growing faster than we can process game
                //  ticks, declare bankruptcy on the extra ones.
                if ticks_to_process >= Self::MAX_TICKS_PER_UPDATE {
                    self.tick.accumulated_delta_time = Duration::zero();
                    break;
                }
            }
        }
        for _ in 0..ticks_to_process {
            self.tick();
        }
        self.tick.ticks_processed_total += ticks_to_process as u128;
        self.tick.ticks_processed_current_loop += ticks_to_process as u128;

        // Always request repainting to ensure that the UI stays up to date.
        // Without this, it only updates the UI if the mouse moves.
        ctx.request_repaint();

        self.session.fps_counter.update();
    }
}
