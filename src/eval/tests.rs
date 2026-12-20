//! Evaluation correctness tests.

use crate::board::GameState;

use super::evaluate;
use super::pawns::{doubled_pawns, isolated_pawns};
use super::pieces::bishop_pairs;

#[test]
fn test_startpos() {
    assert_eq!(evaluate(&GameState::new()), 0);
}

#[test]
fn test_bishop_pairs() {
    let cases = [
        // No bishops
        ("4k3/8/8/8/8/8/8/4K3 w - - 0 1", (0, 0)),

        // Single bishop
        ("4k3/8/8/8/8/8/8/2B1K3 w - - 0 1", (0, 0)),

        // White bishop pair
        ("4k3/8/8/8/8/8/8/2B1KB2 w - - 0 1", (25, 40)),

        // Two bishops on the same square color
        ("4k3/8/8/8/8/4B3/8/2B1K3 w - - 0 1", (0, 0)),

        // Black bishop pair
        ("2b1kb2/8/8/8/8/8/8/4K3 w - - 0 1", (-25, -40)),

        // Both sides have a bishop pair
        ("2b1kb2/8/8/8/8/8/8/2B1KB2 w - - 0 1", (0, 0)),

        // Three bishops, including both square colors
        ("4k3/8/8/8/8/4B3/8/2B1KB2 w - - 0 1", (25, 40)),
    ];

    for (fen, expected) in cases {
        let board = GameState::fen(fen);
        assert_eq!(bishop_pairs(&board), expected, "FEN: {fen}");
    }
}

#[test]
fn test_doubled_pawns() {
    let cases = [
        // No pawns
        ("4k3/8/8/8/8/8/8/4K3 w - - 0 1", (0, 0)),

        // Pawns on different files
        ("4k3/8/8/8/8/8/2PP4/4K3 w - - 0 1", (0, 0)),

        // White doubled pawns
        ("4k3/8/8/8/3P4/8/3P4/4K3 w - - 0 1", (-15, -20)),

        // White tripled pawns
        ("4k3/8/8/8/3P4/3P4/3P4/4K3 w - - 0 1", (-30, -40)),

        // Doubled pawns on two separate files
        ("4k3/8/8/8/8/2PP4/2PP4/4K3 w - - 0 1", (-30, -40)),

        // Black doubled pawns
        ("4k3/3p4/8/3p4/8/8/8/4K3 w - - 0 1", (15, 20)),

        // Both sides have doubled pawns
        ("4k3/3p4/8/3p4/3P4/8/3P4/4K3 w - - 0 1", (0, 0)),

        // Opposing pawns on the same file
        ("4k3/3p4/8/8/8/8/3P4/4K3 w - - 0 1", (0, 0)),
    ];

    for (fen, expected) in cases {
        let board = GameState::fen(fen);
        assert_eq!(doubled_pawns(&board), expected, "FEN: {fen}");
    }
}

#[test]
fn test_isolated_pawns() {
    let cases = [
        // No pawns
        ("4k3/8/8/8/8/8/8/4K3 w - - 0 1", (0, 0)),

        // Single isolated white pawn
        ("4k3/8/8/8/3P4/8/8/4K3 w - - 0 1", (-15, -10)),

        // Friendly pawn on an adjacent file
        ("4k3/8/8/8/3P4/8/2P5/4K3 w - - 0 1", (0, 0)),

        // Enemy pawns do not prevent isolation
        ("4k3/1p6/2p5/8/3P4/8/8/4K3 w - - 0 1", (-15, -10)),

        // Two isolated pawns on the same file
        ("4k3/8/8/8/3P4/8/3P4/4K3 w - - 0 1", (-30, -20)),

        // Isolated pawns on the A and H files
        ("4k3/8/8/8/8/8/P6P/4K3 w - - 0 1", (-30, -20)),

        // Non-isolated pawns on the edge files
        ("4k3/8/8/1P4P1/8/8/P6P/4K3 w - - 0 1", (0, 0)),

        // Single isolated black pawn
        ("4k3/8/8/3p4/8/8/8/4K3 w - - 0 1", (15, 10)),

        // Both sides have an isolated pawn
        ("4k3/3p4/8/8/8/8/3P4/4K3 w - - 0 1", (0, 0)),
    ];

    for (fen, expected) in cases {
        let board = GameState::fen(fen);
        assert_eq!(isolated_pawns(&board), expected, "FEN: {fen}");
    }
}