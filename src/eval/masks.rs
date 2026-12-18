//! Precomputed bitboard masks for static evaluation.
//!
//! Provides compile-time generated file and adjacent-file
//! masks used by pawn structure evaluation.
//!
//! Precomputation avoids generating these masks repeatedly
//! during evaluation. 


use crate::movegen::{FILE_A, FILE_H};

pub(super) const FILE_MASKS: [u64; 8] = generate_file_masks();
pub(super) const ADJACENT_FILE_MASKS: [u64; 8] = generate_adjacent_file_masks();


const fn generate_file_masks() -> [u64; 8]{
    let mut masks = [0u64; 8];
    masks[0] = FILE_A;
    let mut i = 1;
    while i < 8 {
        masks[i] = FILE_A << i;
        i += 1;
    }
    masks
}



const fn generate_adjacent_file_masks() -> [u64; 8]{
    let mut masks = [0u64; 8];
    masks[0] = FILE_A << 1;
    masks[7] = FILE_H >> 1;
    let mut i = 1;
    while i < 7 {
        masks[i] = FILE_MASKS[i - 1] | FILE_MASKS[i + 1];
        i += 1;
    }
    masks
}
