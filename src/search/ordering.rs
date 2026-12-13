//! Move ordering heuristics for improving alpha-beta pruning.
//!
//! Prioritizes the transposition table move, followed by moves
//! scored using MVV-LVA, promotion bonuses and castling bonuses.
//!
//! Moves are currently sorted using cached priority scores.
//!
//! # References
//! - <https://chessprogramming.org/Move_Ordering>
//! - <https://chessprogramming.org/MVV-LVA>

use crate::board::{B, GameState, N, P, Q, R};
use crate::eval::PIECE_VALUES;
use crate::movegen::{Flag, Move};

const BASIC_CAPTURE_BONUS: i32 = 1000;

fn priority_score(board: &GameState, mov: &Move, hash_move: Option<Move>) -> i32 {
    if hash_move == Some(*mov) {
        return i32::MAX;
    }

    let score = match mov.flag {
        Flag::Normal | Flag::DoublePush => 0,
        Flag::Capture => {
            let attacker_val = PIECE_VALUES[board.index_pos_to_piece_type(mov.from)].strict_abs();
            let victim_val = PIECE_VALUES[board.index_pos_to_piece_type(mov.to)].strict_abs();

            victim_val * 10 - attacker_val + BASIC_CAPTURE_BONUS
        }
        Flag::PromoteBishop => (PIECE_VALUES[B] - PIECE_VALUES[P]) * 10,
        Flag::PromoteKnight => (PIECE_VALUES[N] - PIECE_VALUES[P]) * 10,
        Flag::PromoteRook => (PIECE_VALUES[R] - PIECE_VALUES[P]) * 10,
        Flag::PromoteQueen => (PIECE_VALUES[Q] - PIECE_VALUES[P]) * 10,

        Flag::PromoteBishopCapture => {
            let victim_val = PIECE_VALUES[board.index_pos_to_piece_type(mov.to)].strict_abs();
            victim_val * 10 + (PIECE_VALUES[B] - PIECE_VALUES[P]) * 10
        }
        Flag::PromoteKnightCapture => {
            let victim_val = PIECE_VALUES[board.index_pos_to_piece_type(mov.to)].strict_abs();
            victim_val * 10 + (PIECE_VALUES[N] - PIECE_VALUES[P]) * 10
        }
        Flag::PromoteRookCapture => {
            let victim_val = PIECE_VALUES[board.index_pos_to_piece_type(mov.to)].strict_abs();
            victim_val * 10 + (PIECE_VALUES[R] - PIECE_VALUES[P]) * 10
        }
        Flag::PromoteQueenCapture => {
            let victim_val = PIECE_VALUES[board.index_pos_to_piece_type(mov.to)].strict_abs();
            victim_val * 10 + (PIECE_VALUES[Q] - PIECE_VALUES[P]) * 10
        }
        Flag::CastleKingside | Flag::CastleQueenside => 50,
        Flag::EnPassant => PIECE_VALUES[P] * 9 + BASIC_CAPTURE_BONUS,
    };

    score
}

pub(super) fn sort_moves(board: &GameState, moves: &mut [Move], hash_move: Option<Move>) {
    moves.sort_by_cached_key(|mov| -priority_score(board, mov, hash_move))
}
