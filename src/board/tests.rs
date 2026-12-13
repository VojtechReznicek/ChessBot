//! Tests for board representation and state restoration.
//!
//! Verifies coordinate conversions, move execution, castling
//! rights and incremental Zobrist hash consistency.

use crate::movegen::{Flag, Move};
use crate::zobrist::hash_position;

use super::SideToMove::Black;
use super::utils::{index_to_algebraic, square_to_mask};
use super::{GameState, P, Undo, b, n, r};
#[test]
fn test_square_and_index_conversions() {
    assert_eq!(square_to_mask("a1"), 1u64);
    assert_eq!(square_to_mask("h8"), 1u64 << 63);
    assert_eq!(index_to_algebraic(0), "a1");
    assert_eq!(index_to_algebraic(63), "h8");
    for index in 0..64 {
        let notation = index_to_algebraic(index);
        let mask = square_to_mask(&notation);
        assert_eq!(mask, 1u64 << index);
    }
}

#[test]
fn test_make_and_unmake_move() {
    let moves: Vec<Move> = vec![
        Move {
            from: 12,
            to: 28,
            flag: Flag::DoublePush,
        },
        Move {
            from: 11,
            to: 27,
            flag: Flag::DoublePush,
        },
        Move {
            from: 1,
            to: 18,
            flag: Flag::Normal,
        },
        Move {
            from: 6,
            to: 21,
            flag: Flag::Normal,
        },
        Move {
            from: 6,
            to: 23,
            flag: Flag::Normal,
        },
    ];
    let board2 = GameState::new();
    for mov in moves {
        let mut board1 = GameState::new();
        let undo = board1.make_move(mov);
        board1.unmake_move(mov, undo);
        assert_eq!(board1, board2);
    }
}
#[test]
fn black_kingside_castle_moves_h8_rook_to_f8() {
    let mut g = GameState::new();
    g.bitboards[b] &= !(1u64 << 61); // clear f8
    g.bitboards[n] &= !(1u64 << 62); // clear g8
    g.side_to_move = Black;
    let castle = crate::movegen::generate_moves(&g)
        .into_iter()
        .find(|m| m.from == 60 && m.to == 62)
        .expect("castling to g8 should be generated");
    g.make_move(castle);
    assert_ne!(g.bitboards[r] & (1u64 << 61), 0, "rook should be on f8");
    assert_ne!(g.bitboards[r] & (1u64 << 56), 0, "a8 rook should not move");
}

#[test]
fn king_move_make_unmake_restores_castling_rights() {
    let mut g = GameState::new();
    g.bitboards[P] &= !(1u64 << 12); // clear e2 so e1e2 is possible
    let before = g;
    let mov = Move {
        from: 4,
        to: 12,
        flag: Flag::Normal,
    };
    let undo = g.make_move(mov);
    assert!(
        !g.castling_rights.white_kingside,
        "king moved, rights should be gone"
    );
    g.unmake_move(mov, undo);
    assert_eq!(g, before, "unmake must restore the exact previous state");
}

#[test]
fn incremental_hash_matches_full_hash_through_make_and_unmake_move() {
    let fen = "r3k2r/pppppppp/8/8/8/8/PPPPPPPP/R3K2R w KQkq - 0 1";
    let mut board = GameState::fen(fen);
    assert_eq!(board.hash, hash_position(&board));
    let moves = [
        Move {
            from: 4,
            to: 6,
            flag: Flag::CastleKingside,
        },
        Move {
            from: 60,
            to: 62,
            flag: Flag::CastleKingside,
        },
        Move {
            from: 8,
            to: 16,
            flag: Flag::Normal,
        },
    ];
    let mut history: Vec<(Move, Undo)> = Vec::with_capacity(moves.len());
    for mov in moves {
        let undo = board.make_move(mov);
        assert_eq!(board.hash, hash_position(&board));
        history.push((mov, undo));
    }
    while let Some((mov, undo)) = history.pop() {
        board.unmake_move(mov, undo);
        assert_eq!(board.hash, hash_position(&board));
    }
    assert_eq!(board.hash, hash_position(&board));
}
