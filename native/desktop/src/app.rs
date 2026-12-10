//! The window: menus, board, side panel and status line.
//!
//! All game state lives in [`crate::session::Game`]; the search runs in
//! [`crate::worker::Worker`]. This module only translates between them and the
//! screen, so nothing here decides a rule or blocks on a search.

use std::time::Duration;

use eframe::egui::{
    self, Align, Align2, FontId, Key, Layout, Rect, RichText, Sense, Stroke, Ui, Vec2,
};
use iago_engine::Player;
use iago_engine::levels::{DIFFICULTY_NAMES, Level, MAX_DIFFICULTY};

use crate::persist::{self, LoadError};
use crate::session::{Game, Mode, Turn};
use crate::theme::{self, Palette};
use crate::worker::{Reply, Request, Worker};

/// Wall-clock budget per difficulty, matching the Python edition's presets.
fn time_limit(level: &Level) -> Duration {
    match level.number {
        1 => Duration::ZERO,
        2 => Duration::ZERO,
        3 => Duration::from_millis(600),
        4 => Duration::from_millis(2_500),
        _ => Duration::from_millis(5_000),
    }
}

/// A keyboard command that is available right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shortcut {
    NewGame,
    Undo,
    Redo,
    Hint,
    Pass,
}

/// Map a key press to a session command, or `None` when the command is not
/// available (undo with nothing to undo, hint while it is not the player's
/// turn, and so on). Keeping this pure means the shortcuts can be tested
/// without a window.
pub fn shortcut(key: Key, game: &Game) -> Option<Shortcut> {
    match key {
        Key::N => Some(Shortcut::NewGame),
        Key::U if game.can_undo() => Some(Shortcut::Undo),
        Key::R if game.can_redo() => Some(Shortcut::Redo),
        Key::H if game.next_turn() == Turn::Human => Some(Shortcut::Hint),
        Key::P if game.next_turn() == Turn::ForcedPass => Some(Shortcut::Pass),
        _ => None,
    }
}

pub use crate::notation::{parse_square, square_name};

/// One line of explanation for a refused save file.
fn describe_load_error(error: &LoadError) -> String {
    format!("The saved game was not loaded: {error}.")
}

pub struct IagoApp {
    game: Game,
    worker: Worker,
    hint_worker: Worker,
    pending: Option<u64>,
    hint_pending: Option<u64>,
    hint: Option<u8>,
    notice: String,
    selected: Option<u8>,
    high_contrast: bool,
    reduced_motion: bool,
    show_coordinates: bool,
    show_about: bool,
    table_slots: usize,
    last_reply: Option<Reply>,
    engine_spinner: f32,
    autosave: bool,
    /// Set when the last save or load failed, so the status line can say so
    /// once instead of repeating the message every frame.
    storage_notice: Option<String>,
}

impl IagoApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let view = persist::view_settings_path()
            .and_then(|path| persist::ViewSettings::load(&path).ok())
            .unwrap_or_default();
        theme::apply(&cc.egui_ctx, view.high_contrast, view.reduced_motion);
        let (game, notice, storage_notice) = match persist::load_autosave() {
            Some(Ok(saved)) => match saved.into_game() {
                Ok(game) => {
                    let notice = format!(
                        "Resumed the saved game: {} plies played.",
                        game.plies().len()
                    );
                    (game, notice, None)
                }
                Err(error) => (
                    Game::new(8, Mode::HumanVsAi, 3),
                    "Player to move: Black. Arrow keys move the cursor, Enter plays.".to_string(),
                    Some(error.to_string()),
                ),
            },
            Some(Err(error)) => (
                Game::new(8, Mode::HumanVsAi, 3),
                "Player to move: Black. Arrow keys move the cursor, Enter plays.".to_string(),
                Some(describe_load_error(&error)),
            ),
            None => (
                Game::new(8, Mode::HumanVsAi, 3),
                "Player to move: Black. Arrow keys move the cursor, Enter plays.".to_string(),
                None,
            ),
        };
        Self {
            game,
            worker: Worker::new(),
            hint_worker: Worker::new(),
            pending: None,
            hint_pending: None,
            hint: None,
            notice,
            selected: None,
            high_contrast: view.high_contrast,
            reduced_motion: view.reduced_motion,
            show_coordinates: view.show_coordinates,
            show_about: false,
            table_slots: 1 << 17,
            last_reply: None,
            engine_spinner: 0.0,
            autosave: true,
            storage_notice,
        }
    }

    fn store_view_settings(&mut self) {
        let view = persist::ViewSettings {
            high_contrast: self.high_contrast,
            reduced_motion: self.reduced_motion,
            show_coordinates: self.show_coordinates,
        };
        if let Some(path) = persist::view_settings_path() {
            if let Err(error) = view.save(&path) {
                self.storage_notice = Some(format!("View settings could not be saved: {error}."));
            }
        }
    }

    /// Write the current game to the autosave location, reporting failures once.
    fn store(&mut self) {
        if !self.autosave {
            return;
        }
        match persist::autosave(&self.game) {
            Ok(_) => self.storage_notice = None,
            Err(error) => {
                self.storage_notice
                    .get_or_insert_with(|| format!("The game could not be saved: {error}."));
            }
        }
    }

    fn reload_saved(&mut self) {
        match persist::load_autosave() {
            None => self.storage_notice = Some("There is no saved game to reopen.".to_string()),
            Some(Err(error)) => self.storage_notice = Some(describe_load_error(&error)),
            Some(Ok(saved)) => match saved.into_game() {
                Ok(game) => {
                    self.worker.cancel();
                    self.pending = None;
                    self.game = game;
                    self.hint = None;
                    self.selected = None;
                    self.last_reply = None;
                    self.storage_notice = None;
                    self.notice = "Reopened the saved game.".to_string();
                }
                Err(error) => self.storage_notice = Some(describe_load_error(&error)),
            },
        }
    }

    /// Session, for tests that drive the interface state machine.
    pub fn game(&self) -> &Game {
        &self.game
    }

    pub fn palette(&self) -> Palette {
        if self.high_contrast {
            Palette::high_contrast()
        } else {
            Palette::classic()
        }
    }

    // -- state transitions -------------------------------------------------

    fn new_game(&mut self) {
        self.worker.cancel();
        self.hint_worker.cancel();
        self.pending = None;
        self.hint_pending = None;
        let size = self.game.size();
        let mode = self.game.mode();
        let difficulty = self.game.difficulty();
        let mut game = Game::new(size, mode, difficulty);
        game.set_human_side(self.game.human_side());
        self.game = game;
        self.hint = None;
        self.selected = None;
        self.last_reply = None;
        self.notice = "New game. Player to move: Black.".to_string();
        self.store();
    }

    fn undo(&mut self) {
        self.worker.cancel();
        self.pending = None;
        self.hint = None;
        if self.game.undo() {
            self.notice = "Move taken back.".to_string();
        } else {
            self.notice = "There is nothing to take back.".to_string();
        }
        self.selected = None;
        self.store();
    }

    fn redo(&mut self) {
        self.worker.cancel();
        self.pending = None;
        self.hint = None;
        if self.game.redo() {
            self.notice = "Move replayed.".to_string();
        } else {
            self.notice = "There is nothing to replay.".to_string();
        }
        self.selected = None;
        self.store();
    }

    fn play(&mut self, index: u8) {
        match self.game.play(index) {
            Ok(()) => {
                let name = square_name(self.game.size(), index);
                let mover = if self.game.turn() == Player::Black {
                    "White"
                } else {
                    "Black"
                };
                self.notice = format!("Black played {name}; {mover} to move.");
                self.hint = None;
                self.selected = Some(index);
            }
            Err(message) => self.notice = message.to_string(),
        }
        self.after_change();
    }

    fn pass_forced(&mut self) {
        match self.game.pass() {
            Ok(()) => self.notice = "No legal move: turn passed.".to_string(),
            Err(message) => self.notice = message.to_string(),
        }
        self.after_change();
    }

    fn after_change(&mut self) {
        if self.game.finished() {
            self.notice = format!("{} {}", self.notice, self.result_text());
        }
        self.store();
    }

    fn result_text(&self) -> String {
        let (black, white) = self.game.score();
        match self.game.winner() {
            Some(Some(Player::Black)) => format!("Black wins {black}–{white}."),
            Some(Some(Player::White)) => format!("White wins {white}–{black}."),
            Some(None) => format!("Draw {black}–{white}."),
            None => String::new(),
        }
    }

    fn request_engine_move(&mut self) {
        if self.worker.busy() || self.pending.is_some() {
            return;
        }
        let level = self.game.level();
        let seed = self.game.next_seed();
        let request = Request {
            position: self.game.position(),
            level,
            seed,
            time_limit: time_limit(level),
            table_slots: self.table_slots,
        };
        let token = self.worker.start(request);
        self.pending = Some(token);
        self.notice = format!("{} is thinking…", level.name);
    }

    fn request_hint(&mut self) {
        if self.hint_worker.busy() || self.hint_pending.is_some() {
            return;
        }
        let level = iago_engine::levels::get_level(4);
        let request = Request {
            position: self.game.position(),
            level,
            seed: self.game.seed(),
            time_limit: Duration::from_millis(350),
            table_slots: 1 << 15,
        };
        self.hint_pending = Some(self.hint_worker.start(request));
        self.notice = "Looking for a hint…".to_string();
    }

    fn poll_workers(&mut self) {
        if let Some(reply) = self.worker.poll()
            && Some(reply.token) == self.pending
        {
            self.pending = None;
            self.apply_engine_reply(&reply);
        }
        if let Some(reply) = self.hint_worker.poll()
            && Some(reply.token) == self.hint_pending
        {
            self.hint_pending = None;
            if let Some(index) = reply.best {
                self.hint = Some(index);
                let name = square_name(self.game.size(), index);
                self.notice = format!(
                    "Hint: {name} (depth {}, {} nodes).",
                    reply.depth, reply.nodes
                );
            }
        }
    }

    fn apply_engine_reply(&mut self, reply: &Reply) {
        self.last_reply = Some(reply.clone());
        let Some(index) = reply.best else {
            self.pass_forced();
            return;
        };
        match self.game.play(index) {
            Ok(()) => {
                let name = square_name(self.game.size(), index);
                let kind = if reply.exact {
                    "solved".to_string()
                } else {
                    format!("depth {}", reply.depth)
                };
                self.notice = format!(
                    "Computer played {name} ({kind}, {} nodes, score {}).",
                    reply.nodes, reply.score
                );
                self.selected = Some(index);
            }
            Err(message) => self.notice = message.to_string(),
        }
        self.store();
    }

    /// Drive automatic play: forced passes and engine turns.
    fn advance(&mut self, ctx: &egui::Context) {
        match self.game.next_turn() {
            Turn::ForcedPass => {
                let side = self.game.turn();
                let engine = self.game.mode().is_engine(side, self.game.human_side());
                if engine || self.worker.busy() || self.pending.is_some() {
                    self.pass_forced();
                } else {
                    self.notice = "No legal move for you: press Pass (P) to continue.".to_string();
                }
            }
            Turn::Engine => self.request_engine_move(),
            _ => {}
        }
        if self.worker.busy() || self.hint_worker.busy() {
            ctx.request_repaint_after(Duration::from_millis(40));
        }
    }

    // -- widgets -----------------------------------------------------------

    fn menu(&mut self, ui: &mut Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("Game", |ui| {
                if ui.button("New game\tN").clicked() {
                    self.new_game();
                    ui.close();
                }
                if ui
                    .add_enabled(self.game.can_undo(), egui::Button::new("Undo\tU"))
                    .clicked()
                {
                    self.undo();
                    ui.close();
                }
                if ui
                    .add_enabled(self.game.can_redo(), egui::Button::new("Redo\tR"))
                    .clicked()
                {
                    self.redo();
                    ui.close();
                }
                ui.separator();
                let can_hint = self.game.next_turn() == Turn::Human && !self.hint_worker.busy();
                if ui
                    .add_enabled(can_hint, egui::Button::new("Hint\tH"))
                    .clicked()
                {
                    self.request_hint();
                    ui.close();
                }
                let can_pass = self.game.next_turn() == Turn::ForcedPass;
                if ui
                    .add_enabled(can_pass, egui::Button::new("Pass\tP"))
                    .clicked()
                {
                    self.pass_forced();
                    ui.close();
                }
                ui.separator();
                if ui.button("Save now").clicked() {
                    self.autosave = true;
                    self.store();
                    self.notice = match self.storage_notice {
                        None => "Game saved.".to_string(),
                        Some(_) => "The game could not be saved.".to_string(),
                    };
                    ui.close();
                }
                if ui.button("Reopen saved game").clicked() {
                    self.reload_saved();
                    ui.close();
                }
                ui.checkbox(&mut self.autosave, "Autosave")
                    .on_hover_text("Write the game after every move.");
                ui.separator();
                if ui.button("Quit").clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });

            ui.menu_button("Board", |ui| {
                for size in [6u8, 8, 10] {
                    let selected = self.game.size() == size;
                    if ui.radio(selected, format!("{size} × {size}")).clicked() {
                        let mode = self.game.mode();
                        let difficulty = self.game.difficulty();
                        let human = self.game.human_side();
                        self.worker.cancel();
                        self.pending = None;
                        self.game = Game::new(size, mode, difficulty);
                        self.game.set_human_side(human);
                        self.hint = None;
                        self.selected = None;
                        self.notice = format!("New {size} × {size} game.");
                        self.store();
                        ui.close();
                    }
                }
            });

            ui.menu_button("Play", |ui| {
                for mode in Mode::ALL {
                    let selected = self.game.mode() == mode;
                    if ui.radio(selected, mode.label()).clicked() {
                        self.worker.cancel();
                        self.pending = None;
                        self.game.set_mode(mode);
                        self.notice = format!("Mode: {}.", mode.label());
                        self.store();
                        ui.close();
                    }
                }
                ui.separator();
                ui.menu_button("Difficulty", |ui| {
                    for number in 1..=MAX_DIFFICULTY {
                        let level = iago_engine::levels::get_level(number);
                        let selected = self.game.difficulty() == number;
                        let label = format!("{}. {}", level.number, level.name);
                        if ui
                            .radio(selected, label)
                            .on_hover_text(level.description)
                            .clicked()
                        {
                            self.worker.cancel();
                            self.pending = None;
                            self.game.set_difficulty(number);
                            self.notice = format!("Difficulty: {}.", level.name);
                            self.store();
                            ui.close();
                        }
                    }
                });
                ui.menu_button("Play as", |ui| {
                    for (label, side) in [("Black", Player::Black), ("White", Player::White)] {
                        let selected = self.game.human_side() == side;
                        if ui.radio(selected, label).clicked() {
                            self.worker.cancel();
                            self.pending = None;
                            self.game.set_human_side(side);
                            self.notice = format!("You play {label}.");
                            self.store();
                            ui.close();
                        }
                    }
                });
            });

            ui.menu_button("View", |ui| {
                if ui
                    .checkbox(&mut self.high_contrast, "High contrast")
                    .changed()
                {
                    theme::apply(ui.ctx(), self.high_contrast, self.reduced_motion);
                    self.store_view_settings();
                }
                if ui
                    .checkbox(&mut self.reduced_motion, "Reduced motion")
                    .changed()
                {
                    theme::apply(ui.ctx(), self.high_contrast, self.reduced_motion);
                    self.store_view_settings();
                }
                if ui.checkbox(&mut self.show_coordinates, "Board coordinates").changed() {
                    self.store_view_settings();
                }
            });

            ui.menu_button("Help", |ui| {
                if ui.button("About Iago Academy").clicked() {
                    self.show_about = true;
                    ui.close();
                }
            });
        });
    }

    fn toolbar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let (black, white) = self.game.score();
            ui.label(RichText::new("Iago Academy").strong());
            ui.separator();
            ui.label(format!("Black {black}"));
            ui.label(RichText::new("·").weak());
            ui.label(format!("White {white}"));
            ui.separator();
            ui.label(format!("Move {}", self.game.plies().len() + 1));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("New").clicked() {
                    self.new_game();
                }
                if ui
                    .add_enabled(self.game.can_redo(), egui::Button::new("Redo"))
                    .clicked()
                {
                    self.redo();
                }
                if ui
                    .add_enabled(self.game.can_undo(), egui::Button::new("Undo"))
                    .clicked()
                {
                    self.undo();
                }
                let can_hint = self.game.next_turn() == Turn::Human && !self.hint_worker.busy();
                if ui
                    .add_enabled(can_hint, egui::Button::new("Hint"))
                    .clicked()
                {
                    self.request_hint();
                }
                if ui
                    .add_enabled(
                        self.game.next_turn() == Turn::ForcedPass,
                        egui::Button::new("Pass"),
                    )
                    .clicked()
                {
                    self.pass_forced();
                }
                ui.separator();
                let mut difficulty = self.game.difficulty();
                egui::ComboBox::from_id_salt("difficulty")
                    .selected_text(self.game.level().name)
                    .show_ui(ui, |ui| {
                        for number in 1..=MAX_DIFFICULTY {
                            ui.selectable_value(
                                &mut difficulty,
                                number,
                                DIFFICULTY_NAMES[number as usize - 1],
                            );
                        }
                    });
                if difficulty != self.game.difficulty() {
                    self.worker.cancel();
                    self.pending = None;
                    self.game.set_difficulty(difficulty);
                }
            });
        });
    }

    fn status(&mut self, ui: &mut Ui) {
        let turn = self.game.next_turn();
        let mut line = match turn {
            Turn::Human => format!("{} to move.", side_name(self.game.turn())),
            Turn::ForcedPass => format!("{} has no legal move.", side_name(self.game.turn())),
            Turn::Engine => {
                if self.reduced_motion {
                    "Computer is thinking.".to_string()
                } else {
                    self.engine_spinner += 0.15;
                    let dots = ".".repeat((self.engine_spinner as usize % 3) + 1);
                    format!("Computer is thinking{dots}")
                }
            }
            Turn::Finished => self.result_text(),
        };
        if !self.game.plies().is_empty()
            && let Some(name) = self.game.opening_name()
        {
            line.push_str(&format!("  Opening: {name}."));
        }
        ui.label(line);
        ui.label(
            RichText::new(&self.notice)
                .small()
                .color(self.palette().ink_muted),
        );
        if let Some(message) = &self.storage_notice {
            ui.label(
                RichText::new(message)
                    .small()
                    .color(self.palette().last_move),
            );
        }
    }

    /// Draw the board and return the square the pointer clicked, if any.
    fn board(&mut self, ui: &mut Ui) -> Option<u8> {
        let palette = self.palette();
        let size = self.game.size();
        let n = f32::from(size);

        let available = ui.available_size();
        let side = available.x.min(available.y).max(160.0);
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
        let label = if self.show_coordinates {
            (side / (n + 1.2)).clamp(9.0, 20.0)
        } else {
            0.0
        };
        let cell = (side - label) / n;
        let grid = Rect::from_min_size(
            rect.min + Vec2::new(label, label),
            Vec2::new(cell * n, cell * n),
        );

        let painter = ui.painter_at(rect);
        let position = self.game.position();
        let legal = position.legal_moves();
        let focus_square = if response.has_focus() {
            self.selected
        } else {
            None
        };

        for row in 0..size {
            for col in 0..size {
                let square = Rect::from_min_size(
                    grid.min + Vec2::new(f32::from(col) * cell, f32::from(row) * cell),
                    Vec2::splat(cell),
                );
                let index = row * size + col;
                let dark = (row + col) % 2 == 1;
                let fill = if dark {
                    palette.board_dark
                } else {
                    palette.board_light
                };
                painter.rect_filled(square, 0.0, fill);

                if legal & (1u128 << index) != 0 {
                    painter.circle_filled(
                        square.center(),
                        cell * 0.09,
                        palette.ink.gamma_multiply(0.45),
                    );
                }
                if self.hint == Some(index) {
                    painter.circle_stroke(
                        square.center(),
                        cell * 0.32,
                        Stroke::new(2.0, palette.hint),
                    );
                }
                if self.game.last_move() == Some(index) {
                    painter.rect_stroke(
                        square.shrink(cell * 0.16),
                        0.0,
                        Stroke::new(1.5, palette.last_move),
                        egui::StrokeKind::Inside,
                    );
                }
                if focus_square == Some(index) {
                    painter.rect_stroke(
                        square.shrink(1.5),
                        0.0,
                        Stroke::new(2.5, palette.accent),
                        egui::StrokeKind::Inside,
                    );
                }
                match position.disc_at(row, col) {
                    Some(Player::Black) => {
                        painter.circle_filled(square.center(), cell * 0.38, palette.disc_black);
                    }
                    Some(Player::White) => {
                        painter.circle_filled(square.center(), cell * 0.38, palette.disc_white);
                        painter.circle_stroke(square.center(), cell * 0.38, palette.disc_stroke);
                    }
                    None => {}
                }
            }
        }
        painter.rect_stroke(
            grid,
            0.0,
            Stroke::new(1.5, palette.board_edge),
            egui::StrokeKind::Outside,
        );

        if label > 0.0 {
            let font = FontId::new(label * 0.62, egui::FontFamily::Proportional);
            for col in 0..size {
                let x = grid.min.x + (f32::from(col) + 0.5) * cell;
                painter.text(
                    egui::pos2(x, grid.min.y - label * 0.55),
                    Align2::CENTER_CENTER,
                    (b'a' + col) as char,
                    font.clone(),
                    palette.ink_muted,
                );
            }
            for row in 0..size {
                let y = grid.min.y + (f32::from(row) + 0.5) * cell;
                painter.text(
                    egui::pos2(grid.min.x - label * 0.55, y),
                    Align2::CENTER_CENTER,
                    row + 1,
                    font.clone(),
                    palette.ink_muted,
                );
            }
        }

        let description = format!(
            "Board, {size} by {size}. {} to move. Black {} White {}. {} legal moves.",
            side_name(position.turn()),
            position.score().0,
            position.score().1,
            legal.count_ones()
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Image, true, description.clone())
        });

        let mut clicked = None;
        if response.clicked() {
            response.request_focus();
            if let Some(pointer) = response.interact_pointer_pos()
                && grid.contains(pointer)
            {
                let col = ((pointer.x - grid.min.x) / cell) as u8;
                let row = ((pointer.y - grid.min.y) / cell) as u8;
                if row < size && col < size {
                    clicked = Some(row * size + col);
                }
            }
        }
        clicked
    }

    fn keyboard(&mut self, ui: &mut Ui) {
        let size = self.game.size();
        let n = i32::from(size);
        let move_cursor = |current: Option<u8>, dr: i32, dc: i32| -> u8 {
            let start = current.unwrap_or(size * size / 2 - size / 2);
            let row = (i32::from(start / size) + dr).clamp(0, n - 1);
            let col = (i32::from(start % size) + dc).clamp(0, n - 1);
            (row * n + col) as u8
        };
        let (left, right, up, down, enter, escape) = ui.input(|i| {
            (
                i.key_pressed(Key::ArrowLeft),
                i.key_pressed(Key::ArrowRight),
                i.key_pressed(Key::ArrowUp),
                i.key_pressed(Key::ArrowDown),
                i.key_pressed(Key::Enter) || i.key_pressed(Key::Space),
                i.key_pressed(Key::Escape),
            )
        });
        if left {
            self.selected = Some(move_cursor(self.selected, 0, -1));
        }
        if right {
            self.selected = Some(move_cursor(self.selected, 0, 1));
        }
        if up {
            self.selected = Some(move_cursor(self.selected, -1, 0));
        }
        if down {
            self.selected = Some(move_cursor(self.selected, 1, 0));
        }
        if escape {
            self.selected = None;
        }
        let shortcut_keys = [Key::N, Key::U, Key::R, Key::H, Key::P];
        let pressed = ui.input(|i| shortcut_keys.into_iter().find(|key| i.key_pressed(*key)));
        match pressed.and_then(|key| shortcut(key, &self.game)) {
            Some(Shortcut::NewGame) => self.new_game(),
            Some(Shortcut::Undo) => self.undo(),
            Some(Shortcut::Redo) => self.redo(),
            Some(Shortcut::Hint) => self.request_hint(),
            Some(Shortcut::Pass) => self.pass_forced(),
            None => {}
        }
        if enter
            && let Some(index) = self.selected
            && self.game.next_turn() == Turn::Human
        {
            if self.game.is_legal(index) {
                self.play(index);
            } else {
                self.notice = format!("{} is not a legal move.", square_name(size, index));
            }
        }
    }

    fn side_panel(&mut self, ui: &mut Ui) {
        let palette = self.palette();
        ui.heading("Moves");
        let legal = self.game.legal_moves();
        if legal == 0 {
            ui.label(RichText::new("No legal moves.").color(palette.ink_muted));
        } else {
            ui.horizontal_wrapped(|ui| {
                let mut mask = legal;
                while mask != 0 {
                    let index = mask.trailing_zeros() as u8;
                    mask &= mask - 1;
                    let name = square_name(self.game.size(), index);
                    let hint = self.hint == Some(index);
                    let button = egui::Button::new(if hint {
                        RichText::new(name).color(palette.hint).strong()
                    } else {
                        RichText::new(name)
                    });
                    if ui
                        .add_enabled(self.game.next_turn() == Turn::Human, button)
                        .clicked()
                    {
                        self.play(index);
                    }
                }
            });
        }

        ui.add_space(8.0);
        ui.heading("History");
        let mut moves = Vec::new();
        for (ply, record) in self.game.plies().iter().enumerate() {
            let text = match record.index {
                Some(index) => square_name(self.game.size(), index),
                None => "pass".to_string(),
            };
            moves.push(format!(
                "{}. {} {}",
                ply / 2 + 1,
                side_name(record.player),
                text
            ));
        }
        egui::ScrollArea::vertical()
            .max_height(180.0)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for line in moves {
                    ui.label(RichText::new(line).small());
                }
            });

        ui.add_space(8.0);
        ui.heading("Engine");
        let level = self.game.level();
        ui.label(format!("{} — {}", level.number, level.name));
        ui.label(
            RichText::new(level.description)
                .small()
                .color(palette.ink_muted),
        );
        ui.label(
            RichText::new(format!(
                "Depth ceiling {}, exact endgame from {} empty squares, {} node budget.",
                level.depth, level.exact_empties, level.nodes
            ))
            .small()
            .color(palette.ink_muted),
        );
        if let Some(reply) = &self.last_reply {
            let variation = reply
                .pv
                .iter()
                .map(|index| square_name(self.game.size(), *index))
                .collect::<Vec<_>>()
                .join(" ");
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!(
                    "Last search: depth {}, {} nodes, {:.0} nodes/s.",
                    reply.depth,
                    reply.nodes,
                    reply.nps()
                ))
                .small(),
            );
            if !variation.is_empty() {
                ui.label(
                    RichText::new(format!("Line: {variation}"))
                        .small()
                        .color(palette.ink_muted),
                );
            }
        }
    }
}

fn side_name(player: Player) -> &'static str {
    match player {
        Player::Black => "Black",
        Player::White => "White",
    }
}

impl eframe::App for IagoApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll_workers();
        self.advance(&ctx);

        egui::Panel::top("menu")
            .frame(
                egui::Frame::new()
                    .fill(self.palette().paper_deep)
                    .inner_margin(4),
            )
            .show(ui, |ui| self.menu(ui));
        egui::Panel::top("toolbar")
            .frame(
                egui::Frame::new()
                    .fill(self.palette().paper)
                    .inner_margin(6),
            )
            .show(ui, |ui| self.toolbar(ui));
        egui::Panel::bottom("status")
            .frame(
                egui::Frame::new()
                    .fill(self.palette().paper_deep)
                    .inner_margin(6),
            )
            .show(ui, |ui| self.status(ui));

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(self.palette().paper)
                    .inner_margin(10),
            )
            .show(ui, |ui| {
                if ui.available_width() > 640.0 {
                    egui::Panel::right("side")
                        .resizable(true)
                        .default_size(230.0)
                        .frame(
                            egui::Frame::new()
                                .fill(self.palette().paper_deep)
                                .inner_margin(8),
                        )
                        .show(ui, |ui| self.side_panel(ui));
                }
                egui::CentralPanel::default()
                    .frame(egui::Frame::new())
                    .show(ui, |ui| {
                        ui.with_layout(Layout::top_down(Align::Center), |ui| {
                            if let Some(index) = self.board(ui) {
                                if self.game.next_turn() == Turn::Human {
                                    self.play(index);
                                } else {
                                    self.notice = "It is not your turn.".to_string();
                                }
                            }
                            let selected = self
                                .selected
                                .map(|index| {
                                    format!("Cursor on {}.", square_name(self.game.size(), index))
                                })
                                .unwrap_or_else(|| {
                                    "Arrow keys move the cursor; Enter plays.".to_string()
                                });
                            ui.label(
                                RichText::new(selected)
                                    .small()
                                    .color(self.palette().ink_muted),
                            );
                        });
                    });
            });

        self.keyboard(ui);

        if self.show_about {
            let mut open = self.show_about;
            egui::Window::new("About Iago Academy")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .show(&ctx, |ui| {
                    ui.heading(format!("Iago Academy {}", crate::VERSION));
                    ui.label("A Reversi game, practice room and engine laboratory.");
                    ui.label(
                        "Native Rust edition, built on the portable Iago rules and search engine.",
                    );
                    ui.label("MIT licence. No telemetry, no network, no account.");
                    ui.label(
                        RichText::new(
                            "Sound and animation are optional and never required. One autosave \
                             file is kept in the user data directory.",
                        )
                        .small()
                        .color(self.palette().ink_muted),
                    );
                    ui.label(
                        RichText::new(
                            "Keyboard: arrows move the cursor, Enter plays, U undo, R redo, H hint, P pass, N new game.",
                        )
                        .small()
                        .color(self.palette().ink_muted),
                    );
                });
            self.show_about = open;
        }
    }
}
