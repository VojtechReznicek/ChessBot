//! Board representation and game state management.
//!
//! The board is represented using twelve 64-bit bitboards,
//! one for each piece type and color.
//! Square indices range from a1 (0) to h8 (63).
//!
//! GameState also stores castling rights, en passant information,
//! the halfmove clock, side to move, Zobrist hash and game phase.
//!
//! # References
//! - <https://chessprogramming.org/Board_Representation>
//! - <https://chessprogramming.org/Bitboards>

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
