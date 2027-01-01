use crate::movegen::magics::constants::BISHOP_MAGICS;
use crate::movegen::magics::generator::generate_occupancies;
use crate::movegen::magics::masks::BISHOP_OCCUPANCY_MASKS;
use crate::movegen::sliders::bishop_attacks_reference;
use std::sync::OnceLock;

mod constants;
mod generator;
mod masks;
#[cfg(test)]
mod tests;

const BISHOP_ENTRIES: [MagicEntry; 64] =
    generate_magic_entries(&BISHOP_OCCUPANCY_MASKS, &BISHOP_MAGICS);
const BISHOP_TABLE_SIZE: usize = 5248;
static BISHOP_ATTACK_TABLE: OnceLock<[u64; BISHOP_TABLE_SIZE]> = OnceLock::new();

#[derive(Copy, Clone)]
struct MagicEntry {
    mask: u64,
    magic: u64,
    shift: u32,
    offset: usize,
}
impl MagicEntry {
    #[inline]
    fn find_magic_index(&self, occupancy: u64) -> usize {
        let mut res = occupancy;
        res &= self.mask;
        res = res.wrapping_mul(self.magic);
        res >>= self.shift;
        res as usize + self.offset
    }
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

fn generate_bishop_attack_table() -> [u64; BISHOP_TABLE_SIZE] {
    let mut table = [0u64; BISHOP_TABLE_SIZE];

    let mut i = 0;
    while i < 64 {
        let entry = BISHOP_ENTRIES[i];
        let occupancies = generate_occupancies(entry.mask);
        for occupancy in occupancies {
            let attack_bitboard = bishop_attacks_reference(i, occupancy);
            let index = entry.find_magic_index(occupancy);
            table[index] = attack_bitboard;
        }
        i += 1;
    }

    table
}

pub(crate) fn bishop_attacks(square: usize, occupancy: u64) -> u64 {
    let table = BISHOP_ATTACK_TABLE.get_or_init(generate_bishop_attack_table);
    let entry = BISHOP_ENTRIES[square];
    let index = entry.find_magic_index(occupancy);
    table[index]
}
