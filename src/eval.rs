//! This module contains the logic for evaluating chess positions.
//! It always returns a value from the perspective of the player whose turn it is.
//! If the position is good, the value is positive, otherwise the value is negative

use crate::board::{GameState, SideToMove};
use crate::pst::{EG_PST, MG_PST};

pub const PIECE_VALUES: [i32; 12] = [
    100, 310, 320, 500, 900, 0,
    -100, -310, -320, -500, -900, -0,
];

pub fn evaluate(board: &GameState) -> i32 {
    let mut value: i32 = 0;
    value += count_pure_material_value(board);
    value += tapered_eval(board);

    if board.side_to_move == SideToMove::Black { value *= -1; }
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

    (mg_value * phase + eg_value * (24 - phase)) / 24
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_startpos(){
        assert_eq!(evaluate(&GameState::new()), 0);
    }
}