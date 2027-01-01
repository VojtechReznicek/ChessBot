use std::sync::OnceLock;
use crate::movegen::magics::constants::BISHOP_MAGICS;
use crate::movegen::magics::masks::BISHOP_OCCUPANCY_MASKS;

mod masks;
#[cfg(test)]
mod tests;
mod generator;
mod constants;

const BISHOP_ENTRIES: [MagicEntry; 64] = generate_magic_entries(&BISHOP_OCCUPANCY_MASKS, &BISHOP_MAGICS);
const BISHOP_TABLE_SIZE: usize = 5248;
static BISHOP_ATTACK_TABLE: OnceLock<[u64; BISHOP_TABLE_SIZE]> = OnceLock::new();

#[derive(Copy, Clone)]
struct MagicEntry {
    mask: u64,
    magic: u64,
    shift: u32,
    offset: usize,
}


const fn generate_magic_entries(masks: &[u64; 64], magics: &[u64; 64]) -> [MagicEntry; 64] {
    let mut entries = [MagicEntry {
        mask: 0,
        magic: 0,
        shift: 0,
        offset: 0,
    }; 64];
    let mut offset = 0usize;
    let mut i = 0usize;

    while i < 64 {
        let relevant_bits = masks[i].count_ones();
        let entry = MagicEntry {
            mask: masks[i],
            magic: magics[i],
            shift: 64 - relevant_bits,
            offset,
        };
        entries[i] = entry;

        offset += 1usize << relevant_bits;
        i += 1;
    }

    entries
}
