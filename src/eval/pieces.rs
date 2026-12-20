//! Positional evaluation of non-pawn pieces.
//!
//! Evaluates positional features that are not covered by
//! material evaluation or piece-square tables (PST).
//!
//! # Implemented heuristics
//! - Bishop pair
//!
//! Each heuristic returns separate middlegame (MG) and
//! endgame (EG) scores from White's perspective.
//!
//! # References
//! - <https://www.chessprogramming.org/Bishop_Pair>

use crate::board::{B, GameState, b};

pub const LIGHT_SQUARES: u64 = 0x55AA55AA55AA55AA;
pub const DARK_SQUARES: u64 = 0xAA55AA55AA55AA55;

pub(super) fn bishop_pairs(board: &GameState) -> (i32, i32) {
    let white = has_bishop_pair(board.bitboards[B]) as i32;
    let black = has_bishop_pair(board.bitboards[b]) as i32;

    let score = white - black;

    (score * 25, score * 40)
}

fn has_bishop_pair(bitboard: u64) -> bool {
    (LIGHT_SQUARES & bitboard != 0) && (DARK_SQUARES & bitboard != 0)
}
