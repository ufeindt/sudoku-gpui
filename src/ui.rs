//! The GPUI layer: the game window.
//!
//! It only draws a [`Game`] and turns input into calls on it.

mod cell_style;
#[cfg(test)]
mod tests;

use std::collections::HashSet;

use gpui::{
    AnyElement, App, Bounds, Context, Div, FocusHandle, FontWeight, KeyBinding, KeyDownEvent,
    MouseButton, Rgba, TitlebarOptions, Window, WindowBounds, WindowOptions, actions, div,
    prelude::*, px, rgb, size,
};
use sudoku_gpui::board::{Cell, Position};
use sudoku_gpui::game::{Direction, Game};
use sudoku_gpui::puzzle::{PuzzleError, builtin_puzzles};
use sudoku_gpui::symbols::to_symbol;

use cell_style::{CellKind, CellStyle, cell_style};

actions!(board, [MoveUp, MoveDown, MoveLeft, MoveRight, ClearCell]);

/// The key context that the board's key bindings apply in.
const KEY_CONTEXT: &str = "Board";

const CELL_SIZE: f32 = 40.0;
const THIN_LINE: f32 = 1.0;
const THICK_LINE: f32 = 3.0;
const WINDOW_WIDTH: f32 = 720.0;
const WINDOW_HEIGHT: f32 = 800.0;

const WHITE: u32 = 0xffffff;
const TEXT: u32 = 0x111827;
const ENTERED_TEXT: u32 = 0x1d4ed8;
const LINE: u32 = 0x475569;
const GIVEN_BACKGROUND: u32 = 0xe2e8f0;
const SELECTED_BACKGROUND: u32 = 0x93c5fd;
const CONFLICT_BACKGROUND: u32 = 0xfecaca;
const SELECTED_CONFLICT_BACKGROUND: u32 = 0xf87171;
const SOLVED_TEXT: u32 = 0x15803d;

/// The root view: the puzzle picker, the "Solved!" banner and the grid.
struct SudokuApp {
    /// The session, or why the chosen puzzle couldn't be loaded.
    game: Result<Game, PuzzleError>,
    /// The index of the chosen puzzle in [`builtin_puzzles`].
    puzzle: usize,
    focus_handle: FocusHandle,
}

impl SudokuApp {
    /// Creates the view on the first built-in puzzle, with the keyboard focus
    /// on the board.
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);
        Self {
            game: new_game(0),
            puzzle: 0,
            focus_handle,
        }
    }

    /// Applies `change` to the session, if there is one, and redraws.
    fn update_game(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut Game)) {
        if let Ok(game) = &mut self.game {
            change(game);
            cx.notify();
        }
    }

    fn move_selection(&mut self, direction: Direction, cx: &mut Context<Self>) {
        self.update_game(cx, |game| game.move_selection(direction));
    }

    /// Passes a typed character on to the session.
    fn key_down(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        // Shortcuts aren't typing; shift is, for uppercase letters.
        if keystroke.modifiers.control || keystroke.modifiers.platform {
            return;
        }
        if let Some(symbol) = keystroke.key_char.as_ref().and_then(|c| c.chars().next()) {
            self.update_game(cx, |game| game.type_char(symbol));
        }
    }

    /// Starts the built-in puzzle at `index` afresh and focuses the board.
    fn choose_puzzle(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.puzzle = index;
        self.game = new_game(index);
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    fn render_picker(&self, cx: &mut Context<Self>) -> Div {
        let buttons = builtin_puzzles().iter().enumerate().map(|(index, puzzle)| {
            let background = if index == self.puzzle {
                SELECTED_BACKGROUND
            } else {
                GIVEN_BACKGROUND
            };
            div()
                .id(("puzzle", index))
                .debug_selector(move || format!("puzzle-{index}"))
                .px_3()
                .py_1()
                .rounded_md()
                .cursor_pointer()
                .bg(rgb(background))
                .child(puzzle.name)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.choose_puzzle(index, window, cx);
                }))
        });
        div().flex().gap_2().children(buttons)
    }

    /// The line above the grid, which keeps its height while empty so the grid
    /// doesn't move when the puzzle is solved.
    fn render_banner(&self) -> Div {
        let solved = matches!(&self.game, Ok(game) if game.board().is_solved());
        div().h(px(32.0)).text_xl().children(solved.then(|| {
            div()
                .debug_selector(|| "solved".into())
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(SOLVED_TEXT))
                .child("Solved!")
        }))
    }

    fn render_board(&self, cx: &mut Context<Self>) -> AnyElement {
        match &self.game {
            Ok(game) => render_grid(game, cx).into_any_element(),
            Err(error) => div()
                .child(format!("Could not load the puzzle: {error}"))
                .into_any_element(),
        }
    }
}

impl Render for SudokuApp {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(|this, _: &MoveUp, _, cx| {
                this.move_selection(Direction::Up, cx);
            }))
            .on_action(cx.listener(|this, _: &MoveDown, _, cx| {
                this.move_selection(Direction::Down, cx);
            }))
            .on_action(cx.listener(|this, _: &MoveLeft, _, cx| {
                this.move_selection(Direction::Left, cx);
            }))
            .on_action(cx.listener(|this, _: &MoveRight, _, cx| {
                this.move_selection(Direction::Right, cx);
            }))
            .on_action(cx.listener(|this, _: &ClearCell, _, cx| {
                this.update_game(cx, Game::clear);
            }))
            .on_key_down(cx.listener(Self::key_down))
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .gap_3()
            .p_4()
            .bg(rgb(WHITE))
            .text_color(rgb(TEXT))
            .child(self.render_picker(cx))
            .child(self.render_banner())
            .child(self.render_board(cx))
    }
}

/// A session on the built-in puzzle at `index`.
fn new_game(index: usize) -> Result<Game, PuzzleError> {
    // The index comes from the list itself, and the list is never empty.
    builtin_puzzles()[index].load().map(Game::new)
}

fn render_grid(game: &Game, cx: &mut Context<SudokuApp>) -> Div {
    let shape = game.board().shape();
    let conflicts: HashSet<Position> = game.board().conflicts().into_iter().collect();
    let positions: Vec<Position> = shape.positions().collect();
    let rows = positions.chunks(usize::from(shape.side())).map(|row| {
        let cells = row
            .iter()
            .map(|&position| render_cell(game, &conflicts, position, cx));
        div().flex().children(cells)
    });
    div()
        .flex()
        .flex_col()
        .border(px(THICK_LINE))
        .border_color(rgb(LINE))
        .children(rows)
}

fn render_cell(
    game: &Game,
    conflicts: &HashSet<Position>,
    position: Position,
    cx: &mut Context<SudokuApp>,
) -> Div {
    let style = cell_style(game, conflicts, position);
    let symbol = match game.board().cell(position) {
        Ok(Cell::Given(digit) | Cell::Entered(digit)) => Some(to_symbol(digit).to_string()),
        Ok(Cell::Empty) | Err(_) => None,
    };
    let last = game.board().shape().side() - 1;
    let line = |thick: bool, index: u8| match () {
        // The grid's own border closes the last row and column.
        () if index == last => px(0.0),
        () if thick => px(THICK_LINE),
        () => px(THIN_LINE),
    };
    let text_color = if style.kind == CellKind::Entered {
        ENTERED_TEXT
    } else {
        TEXT
    };
    div()
        .debug_selector(move || format!("cell-{}-{}", position.row(), position.col()))
        .size(px(CELL_SIZE))
        .flex()
        .items_center()
        .justify_center()
        .text_xl()
        .border_r(line(style.thick_right, position.col()))
        .border_b(line(style.thick_bottom, position.row()))
        .border_color(rgb(LINE))
        .bg(background(style))
        .text_color(rgb(text_color))
        .when(style.kind == CellKind::Given, |cell| {
            cell.font_weight(FontWeight::BOLD)
        })
        .children(symbol)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                this.update_game(cx, |game| {
                    // The position comes from this game's board, so it fits.
                    let _ = game.select(position);
                });
            }),
        )
}

fn background(style: CellStyle) -> Rgba {
    rgb(match (style.conflict, style.selected) {
        (true, true) => SELECTED_CONFLICT_BACKGROUND,
        (true, false) => CONFLICT_BACKGROUND,
        (false, true) => SELECTED_BACKGROUND,
        (false, false) if style.kind == CellKind::Given => GIVEN_BACKGROUND,
        (false, false) => WHITE,
    })
}

/// Binds the board's keys.
fn bind_keys(cx: &mut App) {
    let context = Some(KEY_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("up", MoveUp, context),
        KeyBinding::new("down", MoveDown, context),
        KeyBinding::new("left", MoveLeft, context),
        KeyBinding::new("right", MoveRight, context),
        KeyBinding::new("backspace", ClearCell, context),
        KeyBinding::new("delete", ClearCell, context),
    ]);
}

/// Opens the game window and runs until it is closed.
pub fn run() {
    gpui_platform::application().run(|cx: &mut App| {
        bind_keys(cx);
        let bounds = Bounds::centered(None, size(px(WINDOW_WIDTH), px(WINDOW_HEIGHT)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("Sudoku".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        let opened = cx.open_window(options, |window, cx| {
            cx.new(|cx| SudokuApp::new(window, cx))
        });
        cx.spawn(async move |cx| {
            if let Err(error) = opened.await {
                eprintln!("could not open the window: {error:#}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
        cx.activate(true);
    });
}
