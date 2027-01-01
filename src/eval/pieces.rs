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

use crate::board::{B, GameState, N, P, R, b, n, p, r};
use crate::eval::masks::{FILE_MASKS, FUTURE_PAWN_ATTACKERS, RANK_MASKS};
use crate::movegen::{FILE_A, FILE_H};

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

pub(super) fn rooks_on_open(board: &GameState) -> (i32, i32) {
    let mut open_rooks = 0;
    let mut semi_open_rooks = 0;

    for file in FILE_MASKS {
        let white_rooks = board.bitboards[R] & file;
        let black_rooks = board.bitboards[r] & file;
        if white_rooks | black_rooks == 0 {
            // Skip if no rook on that file
            continue;
        }

        let white_pawns = board.bitboards[P] & file != 0;
        let black_pawns = board.bitboards[p] & file != 0;

        if white_rooks != 0 {
            if !white_pawns && !black_pawns {
                // Open file
                open_rooks += white_rooks.count_ones() as i32;
            } else if !white_pawns {
                // Semi open for White
                semi_open_rooks += white_rooks.count_ones() as i32;
            }
        }

        if black_rooks != 0 {
            // Open file
            if !white_pawns && !black_pawns {
                // Open file
                open_rooks -= black_rooks.count_ones() as i32;
            } else if !black_pawns {
                // Semi open for Black
                semi_open_rooks -= black_rooks.count_ones() as i32;
            }
        }
    }
    (
        open_rooks * 20 + semi_open_rooks * 12,
        open_rooks * 10 + semi_open_rooks * 5,
    )
}

pub(super) fn knight_outposts(board: &GameState) -> (i32, i32) {
    let mut knight_outposts = 0i32;

    let white_pawns = board.bitboards[P];
    let black_pawns = board.bitboards[p];

    let white_support = ((white_pawns & !FILE_A) << 7) | ((white_pawns & !FILE_H) << 9);

    let black_support = ((black_pawns & !FILE_H) >> 7) | ((black_pawns & !FILE_A) >> 9);

    let white_ranks = RANK_MASKS[3] | RANK_MASKS[4] | RANK_MASKS[5];
    let black_ranks = RANK_MASKS[2] | RANK_MASKS[3] | RANK_MASKS[4];

    let mut white_knights = board.bitboards[N] & white_support & white_ranks;

    let mut black_knights = board.bitboards[n] & black_support & black_ranks;

    while white_knights != 0 {
        let square = white_knights.trailing_zeros() as usize;

        if FUTURE_PAWN_ATTACKERS[0][square] & black_pawns == 0 {
            knight_outposts += 1;
        }

        white_knights &= white_knights - 1;
    }

    while black_knights != 0 {
        let square = black_knights.trailing_zeros() as usize;

        if FUTURE_PAWN_ATTACKERS[1][square] & white_pawns == 0 {
            knight_outposts -= 1;
        }

        black_knights &= black_knights - 1;
    }

    (knight_outposts * 24, knight_outposts * 10)
}

// This will be added after Magic bitboards because it needs generated moves and would slow down the engine too much at this point
/*
pub(super) fn mobility(board: &GameState) -> (i32, i32) {
    let mut knight_squares = 0;
    let mut bishop_squares = 0;
    let mut rook_squares = 0;
    let mut queen_squares = 0;




    (knight_squares * 4 + bishop_squares * 4 + rook_squares * 2 + queen_squares * 1,
     knight_squares * 3 + bishop_squares * 4 + rook_squares * 3 + queen_squares * 2)
}
*/
