//! Pseudo-legal move generation using bitboards.
//!
//! Supports two generation modes:
//! - Normal: generates all pseudo-legal moves.
//! - Tactical: generates captures, en passant and all promotions.
//!
//! Piece-specific generators append moves to a shared vector,
//! avoiding unnecessary temporary allocations.
//! Generated moves are checked for legality during search.
//!
//! # References
//! - <https://chessprogramming.org/Move_Generation>
//! - <https://chessprogramming.org/Bitboards>

mod leapers;
pub(crate) mod movespreloader;
mod pawns;
mod sliders;

mod magics;
#[cfg(test)]
mod tests;

use crate::board::{B, GameState, K, N, P, Q, R, b, k, n, p, q, r};

use self::leapers::{generate_king_moves, generate_knight_moves};
use self::pawns::generate_pawn_moves;
use self::sliders::{generate_bishop_moves, generate_rook_moves};

pub const RANK_2: u64 = 0x000000000000FF00;
pub const RANK_7: u64 = 0x00FF000000000000;
pub const FILE_A: u64 = 0x0101010101010101;
pub const FILE_H: u64 = 0x8080808080808080;

#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Move {
    pub(crate) from: u8,
    pub(crate) to: u8,
    pub(crate) flag: Flag,
}

#[repr(u8)]
#[derive(PartialEq, Eq, Copy, Clone)]
pub enum Flag {
    Normal,
    PromoteQueen,
    PromoteRook,
    PromoteBishop,
    PromoteKnight,
    PromoteQueenCapture,
    PromoteRookCapture,
    PromoteBishopCapture,
    PromoteKnightCapture,
    CastleQueenside,
    CastleKingside,
    DoublePush,
    Capture,
    EnPassant,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MoveGenMode {
    Normal,
    Tactical,
}

fn generate_moves_internal(board: &GameState, mode: MoveGenMode) -> Vec<Move> {
    let mut moves: Vec<Move> = Vec::with_capacity(64);
    let white_pieces = board.bitboards[P]
        | board.bitboards[N]
        | board.bitboards[B]
        | board.bitboards[R]
        | board.bitboards[Q]
        | board.bitboards[K];
    let black_pieces = board.bitboards[p]
        | board.bitboards[n]
        | board.bitboards[b]
        | board.bitboards[r]
        | board.bitboards[q]
        | board.bitboards[k];
    let occupancy = white_pieces | black_pieces;
    generate_knight_moves(board, white_pieces, black_pieces, &mut moves, mode);
    generate_king_moves(
        board,
        white_pieces,
        black_pieces,
        occupancy,
        &mut moves,
        mode,
    );
    generate_pawn_moves(
        board,
        white_pieces,
        black_pieces,
        occupancy,
        &mut moves,
        mode,
    );
    generate_rook_moves(
        board,
        white_pieces,
        black_pieces,
        occupancy,
        &mut moves,
        mode,
    );
    generate_bishop_moves(
        board,
        white_pieces,
        black_pieces,
        occupancy,
        &mut moves,
        mode,
    );

    moves
}

pub fn generate_moves(board: &GameState) -> Vec<Move> {
    generate_moves_internal(board, MoveGenMode::Normal)
}

pub fn generate_tactical_moves(board: &GameState) -> Vec<Move> {
    generate_moves_internal(board, MoveGenMode::Tactical)
}
