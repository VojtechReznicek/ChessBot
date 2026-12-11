//! This module manages all the information about the current game state (chess board and some data for specific chess rules like castling, en passant etc.)
//! and also the functions for making changes on this structure.
//! The chess board is represented as 12 bitboards each for one of the 6 types of pieces for both black and white.
//! Bitboard is an u64 number where each bit is one square on the board and 1 means the square is occupied by the specific piece, otherwise it's empty.
//! This lets me use masks and superfast bitwise operations for moving the pieces (deleting and/or appending them on the board)

#![allow(non_upper_case_globals)]

mod attacks;
mod boardsetup;
mod makemove;
mod utils;

#[cfg(test)]
mod tests;

pub(crate) use self::utils::index_to_algebraic;

pub const P: usize = 0;
pub const N: usize = 1;
pub const B: usize = 2;
pub const R: usize = 3;
pub const Q: usize = 4;
pub const K: usize = 5;
pub const p: usize = 6;
pub const n: usize = 7;
pub const b: usize = 8;
pub const r: usize = 9;
pub const q: usize = 10;
pub const k: usize = 11;
pub const PHASE_VALUES: [u8; 12] = [0, 1, 1, 2, 4, 0, 0, 1, 1, 2, 4, 0];

#[derive(Debug, Eq, PartialEq, Copy, Clone)]
/// The main structure containing all important information about the current game state
pub struct GameState {
    /// The current board position
    pub bitboards: [u64; 12],
    /// The square where to go to take En Passant (NOT where the pawn actually is)
    pub en_passant_mask: u64,
    pub side_to_move: SideToMove,
    pub castling_rights: CastlingRights,
    pub halfmove_clock: u8,
    pub hash: u64,
    pub phase: u8,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SideToMove {
    Black,
    White,
}
#[derive(Debug, Eq, PartialEq, Copy, Clone)]
pub struct CastlingRights {
    pub white_kingside: bool,
    pub white_queenside: bool,
    pub black_kingside: bool,
    pub black_queenside: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct Undo {
    pub captured_piece: Option<usize>,
    pub castling_rights: CastlingRights,
    pub en_passant_mask: u64,
    pub halfmove_clock: u8,
    pub hash: u64,
    pub phase: u8,
}
