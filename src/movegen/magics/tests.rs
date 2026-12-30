use crate::movegen::magics::generator::generate_occupancies;
use crate::movegen::magics::masks::BISHOP_OCCUPANCY_MASKS;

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