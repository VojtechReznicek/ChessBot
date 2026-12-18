//! Move ordering heuristics for improving alpha-beta pruning.
//!
//! Prioritizes the transposition table move, followed by moves
//! scored using MVV-LVA, promotion bonuses and castling bonuses.
//!
//! Moves are currently sorted using insertion sort to avoid redundant heap allocations.
//!
//! # References
//! - <https://chessprogramming.org/Move_Ordering>
//! - <https://chessprogramming.org/MVV-LVA>

use crate::board::{B, GameState, N, P, Q, R};
use crate::eval::PIECE_VALUES;
use crate::movegen::{Flag, Move};
use crate::search::history::{get_history_score, HistoryTable};

const BASIC_CAPTURE_BONUS: i16 = 1000;

fn priority_score(
    board: &GameState,
    mov: &Move,
    hash_move: Option<Move>,
    killer_moves: [Option<Move>; 2],
    history_table: Option<&HistoryTable>,
) -> i16 {
    if hash_move == Some(*mov) {
        return i16::MAX;
    }

    if killer_moves[0] == Some(*mov) {
        return if matches!(mov.flag, Flag::CastleKingside | Flag::CastleQueenside) {
            950
        } else {
            900
        };
    }

    if killer_moves[1] == Some(*mov) {
        return if matches!(mov.flag, Flag::CastleKingside | Flag::CastleQueenside) {
            850
        } else {
            800
        };
    }

    let score = match mov.flag {
        Flag::Normal | Flag::DoublePush => {
            match history_table {
                Some(table) => get_history_score(
                    table,
                    board.side_to_move,
                    *mov,
                ),
                None => 0,
            }
        }
        Flag::Capture => {
            let attacker_val = PIECE_VALUES[board.index_pos_to_piece_type(mov.from)].strict_abs();
            let victim_val = PIECE_VALUES[board.index_pos_to_piece_type(mov.to)].strict_abs();

            (victim_val * 10 - attacker_val) as i16 + BASIC_CAPTURE_BONUS
        }
        Flag::PromoteBishop => (PIECE_VALUES[B] - PIECE_VALUES[P]) as i16 * 10,
        Flag::PromoteKnight => (PIECE_VALUES[N] - PIECE_VALUES[P]) as i16 * 10,
        Flag::PromoteRook => (PIECE_VALUES[R] - PIECE_VALUES[P]) as i16 * 10,
        Flag::PromoteQueen => (PIECE_VALUES[Q] - PIECE_VALUES[P]) as i16 * 10,

        Flag::PromoteBishopCapture => {
            let victim_val = PIECE_VALUES[board.index_pos_to_piece_type(mov.to)].strict_abs();
            (victim_val * 10 + (PIECE_VALUES[B] - PIECE_VALUES[P]) * 10) as i16
        }
        Flag::PromoteKnightCapture => {
            let victim_val = PIECE_VALUES[board.index_pos_to_piece_type(mov.to)].strict_abs();
            (victim_val * 10 + (PIECE_VALUES[N] - PIECE_VALUES[P]) * 10) as i16
        }
        Flag::PromoteRookCapture => {
            let victim_val = PIECE_VALUES[board.index_pos_to_piece_type(mov.to)].strict_abs();
            (victim_val * 10 + (PIECE_VALUES[R] - PIECE_VALUES[P]) * 10) as i16
        }
        Flag::PromoteQueenCapture => {
            let victim_val = PIECE_VALUES[board.index_pos_to_piece_type(mov.to)].strict_abs();
            (victim_val * 10 + (PIECE_VALUES[Q] - PIECE_VALUES[P]) * 10) as i16
        }
        Flag::CastleKingside | Flag::CastleQueenside => 50,
        Flag::EnPassant => PIECE_VALUES[P] as i16 * 9 + BASIC_CAPTURE_BONUS,
    };

    score
}

fn score_moves(
    board: &GameState,
    moves: &[Move],
    scores: &mut [i16],
    hash_move: Option<Move>,
    killer_moves: [Option<Move>; 2],
    history_table: Option<&HistoryTable>,
) {
    for (i, mov) in moves.iter().enumerate() {
        scores[i] = priority_score(board, mov, hash_move, killer_moves, history_table);
    }
}
pub(super) fn sort_moves(
    board: &GameState,
    moves: &mut [Move],
    hash_move: Option<Move>,
    killer_moves: [Option<Move>; 2],
    history_table: Option<&HistoryTable>,
) {
    let mut scores = [0i16; 256];
    score_moves(board, moves, &mut scores, hash_move, killer_moves, history_table);
    insertion_sort(moves, &mut scores);
}

fn insertion_sort(moves: &mut [Move], scores: &mut [i16]) {
    for i in 1..moves.len() {
        let current_move = moves[i];
        let current_score = scores[i];

        let mut j = i;
        while j > 0 && scores[j - 1] < current_score {
            moves[j] = moves[j - 1];
            scores[j] = scores[j - 1];
            j -= 1;
        }

        moves[j] = current_move;
        scores[j] = current_score;
    }
}
