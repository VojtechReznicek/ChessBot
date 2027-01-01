//! Negamax search with alpha-beta pruning and iterative deepening.
//!
//! Uses the transposition table to reuse previous search results
//! and improve move ordering.
//!
//! Pseudo-legal moves are validated before recursive search.
//! At depth zero, the search continues with quiescence search.
//!
//! # References
//! - <https://chessprogramming.org/Negamax>
//! - <https://chessprogramming.org/Alpha-Beta>
//! - <https://chessprogramming.org/Iterative_Deepening>

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::board::{GameState, K, SideToMove, k};
use crate::movegen::{Move, generate_moves};
use crate::search::SearchInfo;
use crate::search::history::{HistoryTable, update_history};
use crate::search::killers::{KillerMoves, MAX_PLY, store_killer};
use crate::tt::{NodeType, TranspositionTable};

use super::ordering::sort_moves;
use super::quiescence::quiescence_search;
use super::time::TimeManagement;
use super::utils::{is_draw, king_is_in_check};

pub(super) fn inner_negamax(
    board: &mut GameState,
    depth: i8,
    mut alpha: i32,
    beta: i32,
    time: &mut TimeManagement,
    transposition_table: &mut TranspositionTable,
    history: &mut Vec<u64>,
    ply: usize,
    killers: &mut KillerMoves,
    history_table: &mut HistoryTable,
) -> i32 {
    time.seldepth = time.seldepth.max(ply);
    if is_draw(board, history) {
        return 0;
    }
    if depth == 0 {
        return quiescence_search(board, alpha, beta, time, history, 0, ply);
    }

    let mut hash_move: Option<Move> = None;
    if let Some(entry) = transposition_table.probe(board.hash) {
        if entry.flag == NodeType::Exact && entry.depth >= depth as u8 {
            return entry.score;
        } else if entry.flag == NodeType::LowerBound
            && entry.depth >= depth as u8
            && entry.score >= beta
        {
            return entry.score;
        } else if entry.flag == NodeType::UpperBound
            && entry.depth >= depth as u8
            && entry.score <= alpha
        {
            return entry.score;
        }
        if entry.best_move.is_some() {
            hash_move = entry.best_move;
        }
    }

    let mut moves = generate_moves(board);
    sort_moves(
        &board,
        &mut moves,
        hash_move,
        killers.get(ply).copied().unwrap_or([None; 2]),
        Some(history_table),
    );
    let mut legal_moves = 0;
    let mut best: i32 = -10_000_000;
    let orig_alpha = alpha;
    let mut bestmove: Option<Move> = None;

    let is_white = board.side_to_move == SideToMove::White;
    for mov in moves {
        time.nodes_passed += 1;
        if time.nodes_passed % 2048 == 0 {
            // Check time

            if time.start.elapsed() >= time.limit || time.stop_signal.load(Ordering::Relaxed) {
                time.stopped = true;
                return 0;
            }
        }

        let undo = board.make_move(mov);

        let king_in_check = king_is_in_check(board, is_white);

        if king_in_check {
            // In a check (illegal move)
            board.unmake_move(mov, undo);
            continue;
        }
        history.push(undo.hash);

        legal_moves += 1;

        let candidate = -(inner_negamax(
            board,
            depth - 1,
            -beta,
            -alpha,
            time,
            transposition_table,
            history,
            ply + 1,
            killers,
            history_table,
        ));
        board.unmake_move(mov, undo);
        history.pop();
        if time.stopped {
            return 0;
        }

        if candidate > best {
            best = candidate;
            bestmove = Some(mov);
            if best > alpha {
                alpha = best;
            }
        }

        if alpha >= beta {
            store_killer(killers, ply, mov);
            update_history(history_table, board.side_to_move, mov, depth as u8);
            break;
        }
    }

    if legal_moves == 0 {
        let king_index = if is_white {
            board.bitboards[K].trailing_zeros() as u8
        } else {
            board.bitboards[k].trailing_zeros() as u8
        };

        return if board.is_attacked(king_index, !is_white) {
            -100_000 - depth as i32 // Checkmate
        } else {
            0 // Stalemate
        };
    }

    if !time.stopped {
        let flag = if best >= beta {
            NodeType::LowerBound
        } else if best <= orig_alpha {
            NodeType::UpperBound
        } else {
            NodeType::Exact
        };
        let store_move = if flag == NodeType::UpperBound {
            None
        } else {
            bestmove
        };
        transposition_table.store(board.hash, depth as u8, best, flag, store_move);
    }

    best
}

pub fn root_negamax(
    board: &mut GameState,
    depth: Option<i8>,
    limit: u64,
    increment: u64,
    transposition_table: &mut TranspositionTable,
    history: &mut Vec<u64>,
    stop_signal: Arc<AtomicBool>,
    infinite: bool,
    mut report: impl FnMut(SearchInfo),
) -> Option<Move> {
    let max_safe_time = limit.saturating_sub(40).max(10);
    let allocated = ((limit / 20) + ((increment / 5) * 3))
        .saturating_sub(40)
        .clamp(10, max_safe_time);

    let mut time: TimeManagement = TimeManagement {
        limit: Duration::from_millis(allocated),
        start: Instant::now(),
        nodes_passed: 0,
        stopped: false,
        stop_signal: stop_signal,
        seldepth: 0,
    };

    transposition_table.new_search();
    let mut moves = generate_moves(board);
    let mut hash_move: Option<Move> = None;
    if let Some(entry) = transposition_table.probe(board.hash)
        && entry.best_move.is_some()
    {
        hash_move = entry.best_move;
    }
    if depth.is_some() || infinite {
        time.limit = Duration::MAX;
    }
    let depth = depth.unwrap_or(127);

    if moves.is_empty() {
        return None;
    }
    sort_moves(&board, &mut moves, hash_move, [None; 2], None);

    let mut best: i32;
    let mut alpha: i32;
    let mut best_mov: Option<Move> = None;

    let mut best_depth_move: Option<Move>;
    let ply: usize = 0;
    let mut killers: KillerMoves = [[None; 2]; MAX_PLY];
    let mut histpry_table: HistoryTable = [[[0; 64]; 64]; 2];

    for i in 1..=depth {
        time.seldepth = 0;
        best = -10_000_000;
        alpha = -10_000_000;
        best_depth_move = None;

        let is_white = board.side_to_move == SideToMove::White;
        let mut scored: Vec<(Move, i32)> = Vec::with_capacity(moves.len());
        for mov in &moves {
            let undo = board.make_move(*mov);

            let king_index = if is_white {
                board.bitboards[K].trailing_zeros() as u8
            } else {
                board.bitboards[k].trailing_zeros() as u8
            };

            if board.is_attacked(king_index, !is_white) {
                board.unmake_move(*mov, undo);
                continue;
            }
            if best_mov.is_none() {
                best_mov = Some(*mov);
            }
            if time.stop_signal.load(Ordering::Relaxed) {
                time.stopped = true;
                board.unmake_move(*mov, undo);
                return best_mov;
            }

            history.push(undo.hash);

            let candidate = -inner_negamax(
                board,
                i - 1,
                -10_000_000,
                -alpha,
                &mut time,
                transposition_table,
                history,
                ply + 1,
                &mut killers,
                &mut histpry_table,
            );
            board.unmake_move(*mov, undo);
            history.pop();
            if time.stopped {
                break;
            }
            scored.push((*mov, candidate));
            if candidate > best {
                best = candidate;
                alpha = best;
                best_depth_move = Some(*mov);
            }
        }
        if !time.stopped {
            if let Some(m) = best_depth_move {
                transposition_table.store(board.hash, i as u8, best, NodeType::Exact, Some(m));

                report(SearchInfo {
                    depth: i,
                    seldepth: time.seldepth,
                    score: best,
                    nodes: time.nodes_passed,
                    elapsed: time.start.elapsed(),
                });
            }
        } else {
            break;
        }

        scored.sort_by_key(|&(_, s)| -s);
        moves = scored.into_iter().map(|(m, _)| m).collect();
        best_mov = best_depth_move;
    }

    best_mov
}
