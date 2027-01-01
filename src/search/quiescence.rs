//! Quiescence search for reducing the horizon effect.
//!
//! Extends the main search with captures and promotions to
//! avoid evaluating tactically unstable positions too early.
//!
//! When in check, all pseudo-legal moves are generated and
//! legal evasions are searched instead of using stand pat.
//!
//! Full move generation is used as a fallback for stalemate
//! detection. Search depth is limited to prevent excessive
//! recursion.
//!
//! # References
//! - <https://chessprogramming.org/Quiescence_Search>

use std::sync::atomic::Ordering;

use crate::board::{GameState, SideToMove};
use crate::eval::evaluate;
use crate::movegen::{generate_moves, generate_tactical_moves};

use super::ordering::sort_moves;
use super::time::TimeManagement;
use super::utils::{has_legal_move, is_draw, king_is_in_check};

const MAX_QDEPTH: u16 = 32;

pub(super) fn quiescence_search(
    board: &mut GameState,
    mut alpha: i32,
    beta: i32,
    time: &mut TimeManagement,
    history: &mut Vec<u64>,
    qdepth: u16,
    ply: usize,
) -> i32 {
    time.seldepth = time.seldepth.max(ply);
    time.nodes_passed += 1;
    if time.nodes_passed % 2048 == 0 {
        if time.start.elapsed() >= time.limit || time.stop_signal.load(Ordering::Relaxed) {
            time.stopped = true;
            return 0;
        }
    }

    let is_white = board.side_to_move == SideToMove::White;
    let mut king_in_check = king_is_in_check(board, is_white);

    let mut moves = if king_in_check {
        generate_moves(board)
    } else {
        generate_tactical_moves(board)
    };

    if !has_legal_move(board, &moves) {
        if king_in_check {
            return -100_000; // Checkmate
        }

        let all_moves = generate_moves(board);

        if !has_legal_move(board, &all_moves) {
            return 0; // Stalemate
        }

        moves.clear();
    }

    if is_draw(board, history) {
        return 0;
    }

    if qdepth >= MAX_QDEPTH {
        return evaluate(board);
    }

    if !king_in_check {
        // Stand pat
        let value = evaluate(board);

        if value >= beta {
            return beta;
        }

        if value > alpha {
            alpha = value;
        }
    }

    sort_moves(board, &mut moves, None, [None; 2], None);

    for mov in moves {
        let undo = board.make_move(mov);
        king_in_check = king_is_in_check(board, is_white);
        if king_in_check {
            // In a check (illegal move)
            board.unmake_move(mov, undo);
            continue;
        }

        history.push(undo.hash);
        let candidate =
            -quiescence_search(board, -beta, -alpha, time, history, qdepth + 1, ply + 1);

        board.unmake_move(mov, undo);
        history.pop();
        if time.stopped {
            return 0;
        }
        if candidate >= beta {
            return beta;
        }
        if candidate > alpha {
            alpha = candidate;
        }
    }
    alpha
}
