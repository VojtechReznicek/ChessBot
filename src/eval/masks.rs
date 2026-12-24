//! Precomputed bitboard masks for static evaluation.
//!
//! Provides compile-time generated file, rank, adjacent-file
//! and passed-pawn masks used by pawn structure evaluation.
//!
//! Passed-pawn masks are indexed by color (0 = Black, 1 = White)
//! and square (a1 = 0). They cover squares strictly ahead of a pawn
//! on its own file and neighboring files.
//!
//! Precomputation avoids generating these masks repeatedly
//! during evaluation.

use crate::movegen::{FILE_A, FILE_H, RANK_2};

pub(super) const FILE_MASKS: [u64; 8] = generate_file_masks();
pub(super) const RANK_MASKS: [u64; 8] = generate_rank_masks();
pub(super) const ADJACENT_FILE_MASKS: [u64; 8] = generate_adjacent_file_masks();
pub(super) const PASSED_PAWNS_MASKS: [[u64; 64]; 2] = generate_passed_pawns_masks();
pub(super) const PAWNS_ATTACKS: [u64; 64] = generate_pawns_attacks();

const fn generate_file_masks() -> [u64; 8] {
    let mut masks = [0u64; 8];
    masks[0] = FILE_A;
    let mut i = 1;
    while i < 8 {
        masks[i] = FILE_A << i;
        i += 1;
    }
    masks
}

const fn generate_rank_masks() -> [u64; 8] {
    let mut masks = [0u64; 8];
    masks[0] = 0x00000000000000FF;
    let mut i = 1;
    while i < 8 {
        masks[i] = masks[0] << i * 8;
        i += 1;
    }
    masks
}

const fn generate_adjacent_file_masks() -> [u64; 8] {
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

const fn generate_passed_pawns_masks() -> [[u64; 64]; 2] {
    let mut result = [[0u64; 64]; 2];
    let mut j = 0;

    while j < 2 {
        let mut i = 0;

        while i < 64 {
            let file = i % 8;
            let rank = i / 8;

            let files = FILE_MASKS[file] | ADJACENT_FILE_MASKS[file];

            let mut ranks = 0u64;

            if j == 0 {
                // Black
                let mut k = 0;

                while k < rank {
                    ranks |= RANK_MASKS[k];
                    k += 1;
                }
            } else {
                // White
                let mut k = rank + 1;

                while k < 8 {
                    ranks |= RANK_MASKS[k];
                    k += 1;
                }
            }

            result[j][i] = files & ranks;
            i += 1;
        }

        j += 1;
    }

    result
}

const fn generate_pawns_attacks() -> [u64; 64] {
    let mut attacks_masks: [u64; 64] = [0u64; 64];

    let mut i: usize = 0;
    while i < 64 {
        let pawn_mask = 1u64 << i;
        if pawn_mask & FILE_A == 0 && pawn_mask & FILE_H == 0 {
            attacks_masks[i] = pawn_mask << 7 | pawn_mask << 9;
        }
        else if pawn_mask & FILE_A != 0 {
            attacks_masks[i] = pawn_mask << 9;
        }
        else if pawn_mask & FILE_H != 0 {
            attacks_masks[i] = pawn_mask << 7;
        }


        attacks_masks[i] = attacks_masks[i] << 8;
        if pawn_mask & RANK_2 != 0 { // Can do double push
            attacks_masks[i] |= attacks_masks[i] << 8;
        }
        i += 1;
    }

    attacks_masks
}