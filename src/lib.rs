//! Game logic for a Sudoku game with boards of any box shape from 2×2 to 6×6.
//!
//! This crate is free of any UI code; the GPUI layer builds on its public API.

#![warn(missing_docs)]

pub mod board;
pub mod game;
pub mod puzzle;
pub mod symbols;
