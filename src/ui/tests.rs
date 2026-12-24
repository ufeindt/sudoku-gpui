//! Tests that drive the window with simulated keys and clicks.

use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use sudoku_gpui::board::Cell;
use sudoku_gpui::puzzle::{builtin_puzzles, parse_puzzle};

use super::{SudokuApp, bind_keys};

fn open(cx: &mut TestAppContext) -> (Entity<SudokuApp>, &mut VisualTestContext) {
    cx.update(bind_keys);
    cx.add_window_view(SudokuApp::new)
}

/// The side length of the board and the selected row and column.
fn state(view: &Entity<SudokuApp>, cx: &mut VisualTestContext) -> (u8, u8, u8) {
    view.read_with(cx, |app, _| {
        let game = app.game.as_ref().unwrap();
        let selection = game.selection();
        (
            game.board().shape().side(),
            selection.row(),
            selection.col(),
        )
    })
}

/// The value of the digit entered in the cell at `row`, `col`, if any.
fn entry(view: &Entity<SudokuApp>, cx: &mut VisualTestContext, row: u8, col: u8) -> Option<u8> {
    view.read_with(cx, |app, _| {
        let board = app.game.as_ref().unwrap().board();
        let position = board.shape().position(row, col).unwrap();
        match board.cell(position).unwrap() {
            Cell::Entered(digit) => Some(digit.value()),
            Cell::Given(_) | Cell::Empty => None,
        }
    })
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx.debug_bounds(selector).expect(selector);
    cx.simulate_click(bounds.center(), Modifiers::none());
}

#[gpui::test]
fn arrow_keys_move_the_selection_from_the_start(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    assert_eq!(state(&view, cx), (6, 0, 0));
    cx.simulate_keystrokes("right right down");
    assert_eq!(state(&view, cx), (6, 1, 2));
    cx.simulate_keystrokes("left up");
    assert_eq!(state(&view, cx), (6, 0, 1));
}

#[gpui::test]
fn typing_enters_a_digit_and_backspace_and_delete_clear_it(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    cx.simulate_keystrokes("right right");
    for clear_key in ["backspace", "delete"] {
        cx.simulate_input("4");
        assert_eq!(entry(&view, cx, 0, 2), Some(4));
        cx.simulate_keystrokes(clear_key);
        assert_eq!(entry(&view, cx, 0, 2), None, "{clear_key}");
    }
}

#[gpui::test]
fn typing_with_control_or_platform_held_is_ignored(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    cx.simulate_keystrokes("right right ctrl-4->4 cmd-4->4");
    assert_eq!(entry(&view, cx, 0, 2), None);
}

#[gpui::test]
fn clicking_a_cell_selects_it_for_typing(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    click(cx, "cell-3-2");
    assert_eq!(state(&view, cx), (6, 3, 2));
    cx.simulate_input("5");
    assert_eq!(entry(&view, cx, 3, 2), Some(5));
}

#[gpui::test]
fn choosing_another_puzzle_starts_it_from_scratch(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    cx.simulate_keystrokes("right right");
    cx.simulate_input("4");
    click(cx, "puzzle-1");
    assert_eq!(state(&view, cx), (9, 0, 0));
    let fresh = builtin_puzzles()[1].load().unwrap();
    view.read_with(cx, |app, _| {
        assert_eq!(app.game.as_ref().unwrap().board(), &fresh);
    });
}

#[gpui::test]
fn choosing_the_current_puzzle_restarts_it(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    cx.simulate_keystrokes("right right");
    cx.simulate_input("4");
    click(cx, "puzzle-0");
    assert_eq!(state(&view, cx), (6, 0, 0));
    assert_eq!(entry(&view, cx, 0, 2), None);
}

#[gpui::test]
fn keys_work_right_after_switching_puzzles(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    click(cx, "puzzle-2");
    cx.simulate_keystrokes("right down");
    assert_eq!(state(&view, cx), (16, 1, 1));
    // The 16×16 puzzle is empty there; shift-b types an uppercase B.
    cx.simulate_keystrokes("shift-b");
    assert_eq!(entry(&view, cx, 1, 1), Some(12));
}

#[gpui::test]
fn shows_solved_until_a_cell_is_cleared(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    // Fill every empty cell but the last one, row 5, column 5.
    view.update(cx, |app, cx| {
        let game = app.game.as_mut().unwrap();
        let shape = game.board().shape();
        let solution = parse_puzzle(shape, builtin_puzzles()[0].solution).unwrap();
        for position in shape.positions() {
            if position == shape.position(5, 5).unwrap() {
                game.select(position).unwrap();
            } else if game.board().cell(position) == Ok(Cell::Empty) {
                let Cell::Given(digit) = solution.cell(position).unwrap() else {
                    panic!("solution has a gap");
                };
                game.select(position).unwrap();
                game.type_char(sudoku_gpui::symbols::to_symbol(digit));
            }
        }
        cx.notify();
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("solved").is_none());

    cx.simulate_input("4");
    assert!(cx.debug_bounds("solved").is_some());

    cx.simulate_keystrokes("backspace");
    assert!(cx.debug_bounds("solved").is_none());
}
