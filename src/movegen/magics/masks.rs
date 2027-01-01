use crate::movegen::movespreloader::{
    NORTH_EAST_ATTACKS, NORTH_WEST_ATTACKS, SOUTH_EAST_ATTACKS, SOUTH_WEST_ATTACKS,
};
use crate::movegen::{FILE_A, FILE_H, RANK_2, RANK_7};
const BOARD_EDGES: u64 = FILE_A | FILE_H | (RANK_2 >> 8) | (RANK_7 << 8);

pub(super) const BISHOP_OCCUPANCY_MASKS: [u64; 64] = generate_bishop_occupancy_masks();

const fn generate_bishop_occupancy_masks() -> [u64; 64] {
    let mut table: [u64; 64] = [0; 64];
    let mut i: usize = 0;
    while i < 64 {
        table[i] = NORTH_EAST_ATTACKS[i]
            | NORTH_WEST_ATTACKS[i]
            | SOUTH_EAST_ATTACKS[i]
            | SOUTH_WEST_ATTACKS[i];
        table[i] &= !BOARD_EDGES;

        i += 1;
    }
    table
}
