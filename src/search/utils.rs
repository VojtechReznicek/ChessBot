//! Search utilities for move legality and draw detection.
//!
//! Provides king-in-check detection and tests whether at
//! least one legal move exists in a generated move list.
//!
//! Detects threefold repetition using position hash history
//! and draws based on the fifty-move rule.
//!
//! # References
//! - <https://chessprogramming.org/Repetitions>

use crate::board::{GameState, K, SideToMove, k};
use crate::movegen::Move;

pub(super) fn has_legal_move(board: &mut GameState, moves: &[Move]) -> bool {
    for &mov in moves {
        let is_white = if board.side_to_move == SideToMove::White {
            true
        } else {
            false
        };
        let undo = board.make_move(mov);
        if !king_is_in_check(board, is_white) {
            board.unmake_move(mov, undo);
            return true;
        } else {
            board.unmake_move(mov, undo)
        }
    }
    false
}

pub(super) fn king_is_in_check(board: &GameState, is_white: bool) -> bool {
    let king_index = if is_white {
        board.bitboards[K].trailing_zeros() as u8
    } else {
        board.bitboards[k].trailing_zeros() as u8
    };

    board.is_attacked(king_index, !is_white)
}

pub(super) fn is_draw(board: &GameState, history: &[u64]) -> bool {
    if board.halfmove_clock >= 100 {
        return true;
    }

    let halfmove = board.halfmove_clock as usize;
    let start = history.len().saturating_sub(halfmove);

    let repeats = history[start..]
        .iter()
        .filter(|&&h| h == board.hash)
        .count();

    if repeats >= 2 {
        return true;
    }
    false
}
