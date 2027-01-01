use crate::movegen::magics::bishop_attacks;
use crate::movegen::magics::generator::{find_bishop_magic, generate_occupancies};
use crate::movegen::magics::masks::BISHOP_OCCUPANCY_MASKS;
use crate::movegen::sliders::bishop_attacks_reference;

#[test]
fn test_bishop_occupancy_mask() {
    assert_eq!(BISHOP_OCCUPANCY_MASKS[0].count_ones(), 6);
    assert_eq!(BISHOP_OCCUPANCY_MASKS[27].count_ones(), 9);
    assert_eq!(BISHOP_OCCUPANCY_MASKS[63].count_ones(), 6);
}

#[test]
fn test_occupancies() {
    assert_eq!(
        generate_occupancies(0b010110),
        vec![0, 2, 4, 6, 16, 18, 20, 22]
    );
}

#[test]
#[ignore]
fn generate_bishop_magics() {
    let mut state = 0x1234_5678_9ABC_DEF0u64;
    let mut magics = [0u64; 64];

    let mut i = 0;
    while i < 64 {
        magics[i] = find_bishop_magic(i, &mut state);
        println!("0x{:016X},", magics[i]);
        i += 1;
    }
}

#[test]
fn test_bishop_magic_attacks() {
    for square in 0..64 {
        let mask = BISHOP_OCCUPANCY_MASKS[square];

        for occupancy in generate_occupancies(mask) {
            assert_eq!(
                bishop_attacks(square, occupancy),
                bishop_attacks_reference(square, occupancy),
                "Square: {square}, occupancy: {occupancy:#018X}"
            );

            let full_occupancy = occupancy | !mask;

            assert_eq!(
                bishop_attacks(square, full_occupancy),
                bishop_attacks_reference(square, full_occupancy)
            );
        }
    }
}
