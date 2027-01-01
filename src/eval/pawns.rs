//! Pawn structure evaluation.
//!
//! Evaluates the arrangement of pawns and their relationships
//! using bitboard operations and precomputed masks.
//!
//! # Implemented heuristics
//! - Doubled pawns
//! - Isolated pawns
//! - Passed pawns
//!
//! Each heuristic returns separate middlegame (MG) and
//! endgame (EG) scores from White's perspective.
//!
//! # References
//! - <https://www.chessprogramming.org/Pawn_Structure>
//! - <https://www.chessprogramming.org/Doubled_Pawn>
//! - <https://www.chessprogramming.org/Isolated_Pawn>
//! - <https://www.chessprogramming.org/Passed_Pawn>

use crate::board::SideToMove::{Black, White};
use crate::board::{GameState, P, p};
use crate::eval::color_index;
use crate::eval::masks::{ADJACENT_FILE_MASKS, FILE_MASKS, PASSED_PAWNS_MASKS};
use crate::movegen::{FILE_A, FILE_H};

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
    for (i, file) in FILE_MASKS.iter().enumerate() {
        if file & board.bitboards[P] != 0 && ADJACENT_FILE_MASKS[i] & board.bitboards[P] == 0 {
            isolated += (file & board.bitboards[P]).count_ones() as i32;
        }
        if file & board.bitboards[p] != 0 && ADJACENT_FILE_MASKS[i] & board.bitboards[p] == 0 {
            isolated -= (file & board.bitboards[p]).count_ones() as i32;
        }
    }
    (isolated * -15, isolated * -10)
}

pub(super) fn passed_pawns(board: &GameState) -> (i32, i32) {
    let mut passed = 0i32;
    let mut white_pawns = board.bitboards[P];
    let mut black_pawns = board.bitboards[p];
    while white_pawns != 0 {
        let square = white_pawns.trailing_zeros() as usize;
        if PASSED_PAWNS_MASKS[color_index(White)][square] & board.bitboards[p] == 0 {
            passed += 1
        }
        white_pawns &= white_pawns - 1;
    }
    while black_pawns != 0 {
        let square = black_pawns.trailing_zeros() as usize;
        if PASSED_PAWNS_MASKS[color_index(Black)][square] & board.bitboards[P] == 0 {
            passed -= 1;
        }
        black_pawns &= black_pawns - 1;
    }

    (passed * 10, passed * 30)
}

pub(super) fn supported_pawns(board: &GameState) -> (i32, i32) {
    let mut supported_pawns: i32 = 0;
    let white_pawns = board.bitboards[P];
    let black_pawns = board.bitboards[p];

    let white_attacks_left = (white_pawns & !FILE_A) << 7;
    let white_attacks_right = (white_pawns & !FILE_H) << 9;
    supported_pawns +=
        (white_pawns & (white_attacks_left | white_attacks_right)).count_ones() as i32;

    let black_attacks_left = (black_pawns & !FILE_H) >> 7;
    let black_attacks_right = (black_pawns & !FILE_A) >> 9;
    supported_pawns -=
        (black_pawns & (black_attacks_left | black_attacks_right)).count_ones() as i32;

    (supported_pawns * 8, supported_pawns * 10)
}

pub(super) fn connected_pawns(board: &GameState) -> (i32, i32) {
    let mut connected_pawns = 0;
    let white_pawns = board.bitboards[P];
    let black_pawns = board.bitboards[p];

    let white_adjacent_left = (white_pawns & !FILE_A) >> 1;
    let white_adjacent_right = (white_pawns & !FILE_H) << 1;
    connected_pawns +=
        (white_pawns & (white_adjacent_left | white_adjacent_right)).count_ones() as i32;

    let black_adjacent_left = (black_pawns & !FILE_A) >> 1;
    let black_adjacent_right = (black_pawns & !FILE_H) << 1;
    connected_pawns -=
        (black_pawns & (black_adjacent_left | black_adjacent_right)).count_ones() as i32;

    (connected_pawns * 4, connected_pawns * 5)
}
