//! Utility functions for board representation.
//!
//! Provides conversions between algebraic coordinates, square
//! indices and bitboards, as well as piece lookup by square.

use super::GameState;

/// Makes a bitboard with a single bit from given coordinates
pub fn square_to_mask(square: &str) -> u64 {
    let bytes = square.as_bytes();
    let col = bytes[0] - b'a';
    let row = bytes[1] - b'1';
    let index = row * 8 + col;
    1u64 << index
}

/// Converts index of a square to proper chess notation
pub fn index_to_algebraic(index: u8) -> String {
    let col = index % 8;
    let row = index / 8;

    let file = (b'a' + col) as char;
    let rank = (b'1' + row) as char;

    format!("{}{}", file, rank)
}

impl GameState {
    pub fn index_pos_to_piece_type(&self, index: u8) -> usize {
        let pos = 1u64 << index;
        for (i, &board) in self.bitboards.iter().enumerate() {
            if board & pos != 0 {
                return i;
            }
        }
        panic!("Nothing at this index!");
    }
}
