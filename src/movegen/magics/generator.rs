use crate::movegen::magics::masks::BISHOP_OCCUPANCY_MASKS;
use crate::movegen::sliders::bishop_attacks_reference;

pub(super) fn generate_occupancies(mask: u64) -> Vec<u64> {
    let mut res: Vec<u64> = Vec::with_capacity(1usize << mask.count_ones());
    let mut subset: u64 = 0;
    loop {
        res.push(subset);
        subset = subset.wrapping_sub(mask) & mask;
        if subset == 0 {
            break;
        }
    }
    res
}

fn random_u64(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

fn random_sparse_u64(state: &mut u64) -> u64 {
    random_u64(state) & random_u64(state) & random_u64(state)
}

pub(super) fn find_bishop_magic(square: usize, state: &mut u64) -> u64 {
    let mask = BISHOP_OCCUPANCY_MASKS[square];
    let occupancies = generate_occupancies(mask);

    let relevant_bits = mask.count_ones();
    let shift = 64 - relevant_bits;
    let table_size = 1usize << relevant_bits;

    let mut attacks: Vec<u64> = Vec::with_capacity(table_size);
    for &occupancy in &occupancies {
        attacks.push(bishop_attacks_reference(square, occupancy));
    }
    let mut table: Vec<Option<u64>> = vec![None; table_size];

    'candidate: loop {
        let magic = random_sparse_u64(state);

        table.fill(None);

        for i in 0..occupancies.len() {
            let occupancy = occupancies[i];
            let expected_attack = attacks[i];
            let index = (occupancy.wrapping_mul(magic) >> shift) as usize;

            match table[index] {
                None => table[index] = Some(expected_attack),
                Some(existing) if existing == expected_attack => {}
                Some(_) => continue 'candidate,
            }
        }

        return magic;
    }
}
