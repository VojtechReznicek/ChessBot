//! Killer move heuristic.
//!
//! Stores quiet moves that caused beta cutoffs at a given ply.
//!
//! # References
//! - <https://www.chessprogramming.org/Killer_Heuristic>

use crate::movegen::{Flag, Move};

pub(super) const MAX_PLY: usize = 128;

pub(super) type KillerMoves = [[Option<Move>; 2]; MAX_PLY];

pub(super) fn store_killer(killers: &mut KillerMoves, ply: usize, mov: Move) {
    if (!is_quiet(mov) || ply >= MAX_PLY) || killers[ply][0] == Some(mov) {
        return;
    }

    killers[ply][1] = killers[ply][0];
    killers[ply][0] = Some(mov);
}

pub(super) fn is_quiet(mov: Move) -> bool {
    matches!(
        mov.flag,
        Flag::Normal | Flag::DoublePush | Flag::CastleKingside | Flag::CastleQueenside
    )
}
