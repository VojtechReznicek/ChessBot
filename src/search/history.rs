//! History heuristic for move ordering.
//!
//! Tracks the success of quiet moves (No matter the position or the ply).
//!
//! # References
//! - <https://chessprogramming.org/History_Heuristic>
//!
use crate::board::SideToMove;
use crate::movegen::Move;

use super::killers::is_quiet;

const MAX_HISTORY_SCORE: i16 = 700;

pub(super) type HistoryTable = [[[i16; 64]; 64]; 2];

pub(super) fn update_history(
    history_table: &mut HistoryTable,
    side_to_move: SideToMove,
    mov: Move,
    depth: u8,
) {
    if !is_quiet(mov) {
        return;
    }
    let color_index = color_to_index(side_to_move);
    let bonus: i16 = (depth as i16).saturating_pow(2);
    let entry = &mut history_table[color_index][mov.from as usize][mov.to as usize];
    *entry = entry.saturating_add(bonus).min(MAX_HISTORY_SCORE);
}

pub(super) fn get_history_score(
    history_table: &HistoryTable,
    side_to_move: SideToMove,
    mov: Move,
) -> i16 {
    if !is_quiet(mov) {
        return 0;
    }
    history_table[color_to_index(side_to_move)][mov.from as usize][mov.to as usize]
}

fn color_to_index(side_to_move: SideToMove) -> usize {
    match side_to_move {
        SideToMove::Black => 0,
        SideToMove::White => 1,
    }
}
