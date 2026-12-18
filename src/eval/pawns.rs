//! Pawn structure evaluation.
//!
//! Evaluates the arrangement of pawns and their relationships
//! using bitboard operations and precomputed masks.
//!
//! # Implemented heuristics
//! - Doubled pawns
//! - Isolated pawns
//!
//! Each heuristic returns separate middlegame (MG) and
//! endgame (EG) scores from White's perspective.
//!
//! # References
//! - <https://www.chessprogramming.org/Pawn_Structure>
//! - <https://www.chessprogramming.org/Doubled_Pawn>
//! - <https://www.chessprogramming.org/Isolated_Pawn>

use crate::board::{p, GameState, P};
use crate::eval::masks::{ADJACENT_FILE_MASKS, FILE_MASKS};

pub(super) fn doubled_pawns(board: &GameState) -> (i32, i32) {
    let mut doubled = 0i32;

    for mask in FILE_MASKS {

        let white = (board.bitboards[P] & mask).count_ones().saturating_sub(1);

        let black = (board.bitboards[p] & mask).count_ones().saturating_sub(1);

        doubled += black as i32 - white as i32;
    }

    (doubled * 15, doubled * 20) // (MG, EG)
}


pub(super) fn isolated_pawns(board: &GameState) -> (i32, i32) {
    let mut isolated = 0i32;
    for (i, file) in FILE_MASKS.iter().enumerate(){
        if file & board.bitboards[P] != 0 && ADJACENT_FILE_MASKS[i] & board.bitboards[P] == 0 {
            isolated += (file & board.bitboards[P]).count_ones() as i32;
        }
        if file & board.bitboards[p] != 0 && ADJACENT_FILE_MASKS[i] & board.bitboards[p] == 0 {
            isolated -= (file & board.bitboards[p]).count_ones() as i32;
        }

    }
    (isolated * -15, isolated * -10)
}