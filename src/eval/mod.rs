//! Static position evaluation.
//!
//! Combines material values, piece-square tables and positional
//! heuristics for pawn structure and non-pawn pieces.
//!
//! Positional heuristics contribute separate middlegame and
//! endgame scores before tapered interpolation.
//!
//! The game phase determines the interpolation between
//! middlegame and endgame positional scores.
//!
//! Evaluation is expressed in centipawns from the perspective
//! of the side to move.
//!
//! # References
//! - <https://www.chessprogramming.org/Evaluation>
//! - <https://www.chessprogramming.org/Piece-Square_Tables>
//! - <https://www.chessprogramming.org/Tapered_Eval>

mod pst;

mod masks;
mod pawns;
mod pieces;
#[cfg(test)]
mod tests;

use self::pst::{EG_PST, MG_PST};
use crate::board::{GameState, SideToMove};
use crate::eval::pawns::{
    connected_pawns, doubled_pawns, isolated_pawns, passed_pawns, supported_pawns,
};
use crate::eval::pieces::{bishop_pairs, knight_outposts, rooks_on_open};

pub const PIECE_VALUES: [i32; 12] = [100, 310, 320, 500, 900, 0, -100, -310, -320, -500, -900, -0];

pub fn evaluate(board: &GameState) -> i32 {
    let mut value: i32 = 0;
    value += count_pure_material_value(board);
    value += tapered_eval(board);

    if board.side_to_move == SideToMove::Black {
        value *= -1;
    }
    value
}

fn count_pure_material_value(board: &GameState) -> i32 {
    let mut value: i32 = 0;
    for i in 0..12 {
        value += board.bitboards[i].count_ones() as i32 * PIECE_VALUES[i];
    }
    value
}

fn tapered_eval(board: &GameState) -> i32 {
    let mut mg_value: i32 = 0;
    let mut eg_value: i32 = 0;
    for (i, bitboard) in board.bitboards.iter().enumerate() {
        let mg_pst = &MG_PST[i % 6];
        let eg_pst = &EG_PST[i % 6];

        let mut copy_bitboard = *bitboard;
        while copy_bitboard != 0 {
            let mut index = copy_bitboard.trailing_zeros() as usize;

            if i >= 6 {
                index ^= 56;
                mg_value -= mg_pst[index] as i32;
                eg_value -= eg_pst[index] as i32;
            } else {
                mg_value += mg_pst[index] as i32;
                eg_value += eg_pst[index] as i32;
            }
            copy_bitboard &= copy_bitboard - 1;
        }
    }
    let phase = board.phase.min(24) as i32;

    add_score(&mut mg_value, &mut eg_value, doubled_pawns(board));
    add_score(&mut mg_value, &mut eg_value, bishop_pairs(board));
    add_score(&mut mg_value, &mut eg_value, isolated_pawns(board));
    add_score(&mut mg_value, &mut eg_value, passed_pawns(board));
    add_score(&mut mg_value, &mut eg_value, rooks_on_open(board));
    add_score(&mut mg_value, &mut eg_value, supported_pawns(board));
    add_score(&mut mg_value, &mut eg_value, connected_pawns(board));
    add_score(&mut mg_value, &mut eg_value, knight_outposts(board));

    (mg_value * phase + eg_value * (24 - phase)) / 24
}

fn add_score(mg: &mut i32, eg: &mut i32, score: (i32, i32)) {
    *mg += score.0;
    *eg += score.1;
}

pub fn color_index(color: SideToMove) -> usize {
    match color {
        SideToMove::Black => 0,
        SideToMove::White => 1,
    }
}
