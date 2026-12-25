//! Evaluation correctness tests.

use crate::board::GameState;

use super::evaluate;
use super::pawns::{
    doubled_pawns, isolated_pawns, passed_pawns,
    supported_pawns, connected_pawns,
};
use super::pieces::{
    bishop_pairs, rooks_on_open, knight_outposts,
};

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

#[test]
fn test_passed_pawns() {
    let cases = [
        // No pawns
        ("4k3/8/8/8/8/8/8/4K3 w - - 0 1", (0, 0)),

        // White passed pawn
        ("4k3/8/8/8/3P4/8/8/4K3 w - - 0 1", (10, 30)),

        // Black passed pawn
        ("4k3/8/8/3p4/8/8/8/4K3 w - - 0 1", (-10, -30)),

        // Opposing pawns blocking each other
        ("4k3/8/8/3p4/3P4/8/8/4K3 w - - 0 1", (0, 0)),

        // Enemy pawn on an adjacent file
        ("4k3/8/2p5/8/3P4/8/8/4K3 w - - 0 1", (0, 0)),

        // Two white passed pawns
        ("4k3/8/8/8/P6P/8/8/4K3 w - - 0 1", (20, 60)),

        // Both sides have a passed pawn
        ("4k3/8/8/3P4/3p4/8/8/4K3 w - - 0 1", (0, 0)),
    ];

    for (fen, expected) in cases {
        let board = GameState::fen(fen);
        assert_eq!(passed_pawns(&board), expected, "FEN: {fen}");
    }
}

#[test]
fn test_rooks_on_open() {
    let cases = [
        // White rook on an open file
        ("4k3/8/8/8/8/8/8/3RK3 w - - 0 1", (20, 10)),

        // White rook on a semi-open file
        ("4k3/3p4/8/8/8/8/8/3RK3 w - - 0 1", (12, 5)),

        // White rook blocked by a friendly pawn
        ("4k3/8/8/8/8/8/3P4/3RK3 w - - 0 1", (0, 0)),

        // Black rook on an open file
        ("3rk3/8/8/8/8/8/8/4K3 w - - 0 1", (-20, -10)),

        // Black rook on a semi-open file
        ("3rk3/8/8/8/8/8/3P4/4K3 w - - 0 1", (-12, -5)),

        // Two white rooks on the same open file
        ("4k3/8/8/8/8/3R4/8/3RK3 w - - 0 1", (40, 20)),

        // Both sides have a rook on an open file
        ("3rk3/8/8/8/8/8/8/3RK3 w - - 0 1", (0, 0)),
    ];

    for (fen, expected) in cases {
        let board = GameState::fen(fen);
        assert_eq!(rooks_on_open(&board), expected, "FEN: {fen}");
    }
}

#[test]
fn test_supported_pawns() {
    let cases = [
        // Unsupported pawn
        ("4k3/8/8/8/3P4/8/8/4K3 w - - 0 1", (0, 0)),

        // Supported white pawn
        ("4k3/8/8/8/3P4/2P5/8/4K3 w - - 0 1", (8, 10)),

        // Supported black pawn
        ("4k3/8/2p5/3p4/8/8/8/4K3 w - - 0 1", (-8, -10)),

        // Pawn supported by two pawns, counted once
        ("4k3/8/8/8/3P4/2P1P3/8/4K3 w - - 0 1", (8, 10)),

        // Pawn chain with two supported pawns
        ("4k3/8/8/4P3/3P4/2P5/8/4K3 w - - 0 1", (16, 20)),

        // No support across board edges
        ("4k3/8/8/8/P7/8/7P/4K3 w - - 0 1", (0, 0)),
    ];

    for (fen, expected) in cases {
        let board = GameState::fen(fen);
        assert_eq!(supported_pawns(&board), expected, "FEN: {fen}");
    }
}

#[test]
fn test_connected_pawns() {
    let cases = [
        // Single pawn
        ("4k3/8/8/8/3P4/8/8/4K3 w - - 0 1", (0, 0)),

        // Two horizontally connected white pawns
        ("4k3/8/8/8/2PP4/8/8/4K3 w - - 0 1", (8, 10)),

        // Two horizontally connected black pawns
        ("4k3/8/8/2pp4/8/8/8/4K3 w - - 0 1", (-8, -10)),

        // Three connected pawns, each counted once
        ("4k3/8/8/8/2PPP3/8/8/4K3 w - - 0 1", (12, 15)),

        // Diagonal support is not horizontal connection
        ("4k3/8/8/8/3P4/2P5/8/4K3 w - - 0 1", (0, 0)),

        // No connection across board edges
        ("4k3/8/8/8/8/P7/7P/4K3 w - - 0 1", (0, 0)),
    ];

    for (fen, expected) in cases {
        let board = GameState::fen(fen);
        assert_eq!(connected_pawns(&board), expected, "FEN: {fen}");
    }
}

#[test]
fn test_knight_outposts() {
    let cases = [
        // White knight outpost on d5
        ("4k3/8/8/3N4/2P5/8/8/4K3 w - - 0 1", (24, 10)),

        // Black knight outpost on d4
        ("4k3/8/8/2p5/3n4/8/8/4K3 w - - 0 1", (-24, -10)),

        // Knight without pawn support
        ("4k3/8/8/3N4/8/8/8/4K3 w - - 0 1", (0, 0)),

        // Supported knight on a rank that is too low
        ("4k3/8/8/8/8/3N4/2P5/4K3 w - - 0 1", (0, 0)),

        // White outpost threatened by a future single push
        ("4k3/2p5/8/3N4/2P5/8/8/4K3 w - - 0 1", (0, 0)),

        // Black outpost threatened by a future single push
        ("4k3/8/8/2p5/3n4/8/2P5/4K3 w - - 0 1", (0, 0)),

        // White outpost threatened by a future double push
        ("4k3/4p3/8/8/3N4/2P5/8/4K3 w - - 0 1", (0, 0)),

        // Black outpost threatened by a future double push
        ("4k3/8/2p5/3n4/8/8/4P3/4K3 w - - 0 1", (0, 0)),

        // Knight outpost on the A file
        ("4k3/8/8/8/N7/1P6/8/4K3 w - - 0 1", (24, 10)),
    ];

    for (fen, expected) in cases {
        let board = GameState::fen(fen);
        assert_eq!(knight_outposts(&board), expected, "FEN: {fen}");
    }
}