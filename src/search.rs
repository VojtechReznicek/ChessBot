//! This module implements the Negamax search algorithm.
//! Negamax is used instead of standard Minimax because they are mathematically equivalent in zero-sum games,
//! but Negamax simplifies the implementation into a single maximizing loop.
//! Returning values are simply negated between plies (what is great for White is equally terrible for Black).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use crate::board::{GameState, SideToMove, k, K, B, P, R, Q, N};
use crate::eval::{evaluate, PIECE_VALUES};
use crate::movegen::{generate_moves, Move, Flag};
use crate::tt::{NodeType, TranspositionTable};

const BASIC_CAPTURE_BONUS: i32 = 1000;
const MAX_QDEPTH: u16 = 16;

#[derive(Clone, Debug)]
pub struct TimeManagement {
    limit: Duration,
    start: Instant,
    nodes_passed: u64,
    stopped: bool,
    stop_signal: Arc<AtomicBool>,
}

fn quiescence_search(board: &mut GameState, mut alpha: i32, beta: i32, time: &mut TimeManagement, history: &mut Vec<u64>, qdepth: u16) -> i32 {
    time.nodes_passed += 1;
    if time.nodes_passed % 2048 == 0{
        if time.start.elapsed() >= time.limit || time.stop_signal.load(Ordering::Relaxed){
                time.stopped = true;
                return 0
        }
    }

    let is_white = board.side_to_move == SideToMove::White;
    let mut king_in_check = king_is_in_check(board, is_white);

    let mut moves = generate_moves(board);

    if !has_legal_move(board, &moves) {
        return if king_in_check {
            -100_000 // Checkmate
        } else {
            0 // Stalemate
        }
    }

    if is_draw(board, history){
        return 0
    }

    if qdepth >= MAX_QDEPTH{
        return evaluate(board)
    }

    if !king_in_check {  // Stand pat
        let value = evaluate(board);
        if value >= beta { return beta; }
        if value > alpha {
            alpha = value;
        }
    }

    if !king_in_check{
        moves.retain(|mov| matches!(mov.flag, Flag::Capture | Flag::PromoteBishopCapture | Flag::PromoteKnightCapture
            | Flag::PromoteRookCapture | Flag::PromoteQueenCapture | Flag::PromoteBishop | Flag::PromoteKnight | Flag::PromoteRook | Flag::PromoteQueen | Flag::EnPassant));
    }

    sort_moves(&board, &mut moves, None);


    for mov in moves {
        let undo = board.make_move(mov);
        king_in_check = king_is_in_check(board, is_white);
        if king_in_check { // In a check (illegal move)
            board.unmake_move(mov, undo);
            continue;
        }

        history.push(undo.hash);
        let candidate = -quiescence_search(board, -beta, -alpha, time, history, qdepth + 1);

        board.unmake_move(mov, undo);
        history.pop();
        if time.stopped {
            return 0;
        }
        if candidate >= beta {
            return beta;
        }
        if candidate > alpha {
            alpha = candidate;
        }
    }
    alpha
}

fn inner_negamax(board: &mut GameState, depth: i8, mut alpha: i32, beta: i32, time: &mut TimeManagement, transposition_table: &mut TranspositionTable, history: &mut Vec<u64>) -> i32 {
    if is_draw(board, history) {
        return 0;
    }
    if depth == 0 {
        return quiescence_search(board, alpha, beta, time, history, 0)
    }

    let mut hash_move: Option<Move> = None;
    if let Some(entry) = transposition_table.probe(board.hash) {
        if entry.flag == NodeType::Exact && entry.depth >= depth as u8 {
            return entry.score;
        } else if entry.flag == NodeType::LowerBound && entry.depth >= depth as u8 && entry.score >= beta {
            return entry.score;
        } else if entry.flag == NodeType::UpperBound && entry.depth >= depth as u8 && entry.score <= alpha {
            return entry.score;
        }
        if entry.best_move.is_some() {
            hash_move = entry.best_move;
        }
    }


    let mut moves = generate_moves(board);
    sort_moves(&board, &mut moves, hash_move);
    let mut legal_moves = 0;
    let mut best: i32 = -10_000_000;
    let orig_alpha = alpha;
    let mut bestmove: Option<Move> = None;

    let is_white = board.side_to_move == SideToMove::White;
    for mov in moves {
        time.nodes_passed += 1;
        if time.nodes_passed % 2048 == 0 { // Check time

            if time.start.elapsed() >= time.limit || time.stop_signal.load(Ordering::Relaxed){
                time.stopped = true;
                return 0
            }
        }


        let undo = board.make_move(mov);

        let king_in_check = king_is_in_check(board, is_white);

        if king_in_check { // In a check (illegal move)
            board.unmake_move(mov, undo);
            continue;
        }
        history.push(undo.hash);

        legal_moves += 1;

        let candidate = -(inner_negamax(board, depth - 1, -beta, -alpha, time, transposition_table, history));
        board.unmake_move(mov, undo);
        history.pop();
        if time.stopped { return 0 }

        if candidate > best {
            best = candidate;
            bestmove = Some(mov);
            if best > alpha {
                alpha = best;
            }
        }

        if alpha >= beta {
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
        }
    }

    if !time.stopped {
        let flag = if best >= beta { NodeType::LowerBound }
        else if best <= orig_alpha { NodeType::UpperBound }
        else { NodeType::Exact };
        let store_move = if flag == NodeType::UpperBound { None } else { bestmove };
        transposition_table.store(board.hash, depth as u8, best, flag, store_move);
    }

    best
}


pub fn root_negamax(board: &mut GameState, depth: Option<i8>, limit: u64, increment: u64, transposition_table: &mut TranspositionTable,
                    history: &mut Vec<u64>, stop_signal: Arc<AtomicBool>, infinite: bool) -> Option<Move> {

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
    };

    transposition_table.new_search();
    let mut moves = generate_moves(board);
    let mut hash_move: Option<Move> = None;
    if let Some(entry) = transposition_table.probe(board.hash) && entry.best_move.is_some() {
        hash_move = entry.best_move;
    }
    if depth.is_some() || infinite {
        time.limit = Duration::MAX;
    }
    let depth = depth.unwrap_or(127);

    if moves.is_empty() {
        return None;
    }
    sort_moves(&board, &mut moves, hash_move);

    let mut best: i32;
    let mut alpha: i32;
    let mut best_mov: Option<Move> = None;

    let mut best_depth_move: Option<Move>;

    for i in 1..=depth {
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
                continue
            }
            if best_mov.is_none() {
                best_mov = Some(*mov);
            }
            if time.stop_signal.load(Ordering::Relaxed){
                time.stopped = true;
                board.unmake_move(*mov, undo);
                return best_mov;
            }

            history.push(undo.hash);

            let candidate = -(inner_negamax(board, i - 1, -10_000_000, -alpha, &mut time, transposition_table, history));
            board.unmake_move(*mov, undo);
            history.pop();
            if time.stopped { break }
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
            }
        }
        else { break }

        scored.sort_by_key(|&(_, s)| -s);
        moves = scored.into_iter().map(|(m, _)| m).collect();
        best_mov = best_depth_move;
    }

    best_mov
}


fn priority_score(board: &GameState, mov: &Move, hash_move: Option<Move>) -> i32 {

    if hash_move == Some(*mov) { return i32::MAX; }

    let score = match mov.flag {
        Flag::Normal | Flag::DoublePush => 0,
        Flag::Capture => {
            let attacker_val = PIECE_VALUES[board.index_pos_to_piece_type(mov.from)].strict_abs();
            let victim_val = PIECE_VALUES[board.index_pos_to_piece_type(mov.to)].strict_abs();

            victim_val * 10 - attacker_val + BASIC_CAPTURE_BONUS
        },
        Flag::PromoteBishop => {
            (PIECE_VALUES[B] - PIECE_VALUES[P]) * 10
        },
        Flag::PromoteKnight => {
            (PIECE_VALUES[N] - PIECE_VALUES[P]) * 10
        },
        Flag::PromoteRook => {
            (PIECE_VALUES[R] - PIECE_VALUES[P]) * 10
        },
        Flag::PromoteQueen => {
            (PIECE_VALUES[Q] - PIECE_VALUES[P]) * 10
        },

        Flag::PromoteBishopCapture => {
            let victim_val = PIECE_VALUES[board.index_pos_to_piece_type(mov.to)].strict_abs();
            victim_val * 10 + (PIECE_VALUES[B] - PIECE_VALUES[P]) * 10
        },
        Flag::PromoteKnightCapture => {
            let victim_val = PIECE_VALUES[board.index_pos_to_piece_type(mov.to)].strict_abs();
            victim_val * 10 + (PIECE_VALUES[N] - PIECE_VALUES[P]) * 10
        },
        Flag::PromoteRookCapture => {
            let victim_val = PIECE_VALUES[board.index_pos_to_piece_type(mov.to)].strict_abs();
            victim_val * 10 + (PIECE_VALUES[R] - PIECE_VALUES[P]) * 10
        },
        Flag::PromoteQueenCapture => {
            let victim_val = PIECE_VALUES[board.index_pos_to_piece_type(mov.to)].strict_abs();
            victim_val * 10 + (PIECE_VALUES[Q] - PIECE_VALUES[P]) * 10
        },
        Flag::CastleKingside | Flag::CastleQueenside => {
            50
        },
        Flag::EnPassant => PIECE_VALUES[P] * 9 + BASIC_CAPTURE_BONUS
    };

    score
}

fn sort_moves(board: &GameState, moves: &mut [Move], hash_move: Option<Move>) {
    moves.sort_by_cached_key(|mov| -priority_score(board, mov, hash_move))
}

fn has_legal_move(board: &mut GameState, moves: &[Move]) -> bool {
    for &mov in moves {
        let is_white = if board.side_to_move == SideToMove::White { true } else { false };
        let undo =board.make_move(mov);
        if !king_is_in_check(board, is_white) {
            board.unmake_move(mov, undo);
            return true
        }
        else { board.unmake_move(mov, undo) }
    }
    false
}

fn king_is_in_check(board: &GameState, is_white: bool) -> bool {
    let king_index = if is_white {
        board.bitboards[K].trailing_zeros() as u8
    } else {
        board.bitboards[k].trailing_zeros() as u8
    };

    board.is_attacked(king_index, !is_white)
}

fn is_draw(board: &GameState, history: &[u64]) -> bool {
    if board.halfmove_clock >= 100 {
        return true;
    }

    let halfmove = board.halfmove_clock as usize;
    let start = history.len().saturating_sub(halfmove);

    let repeats = history[start..].iter().filter(|&&h| h == board.hash).count();

    if repeats >= 2 {
        return true;
    }
    false
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bench_move_ordering() {
        let positions = [
            ("Startpos", "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"),
            ("Kiwipete (tactical)", "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1"),
            ("Middlegame", "r2q1rk1/pP1p2pp/Q4n2/bbp1p3/Np6/1B3NBn/pPPP1PPP/R3K2R b KQ - 0 1"),
        ];

        let depth = 5;
        let mut total_nodes: u64 = 0;
        let total_start = Instant::now();

        println!("\n--- Benchmark (depth {}) ---", depth);
        for (name, fen) in positions {
            let mut board = GameState::fen(fen);
            let mut time = TimeManagement {
                limit: Duration::MAX,
                start: Instant::now(),
                nodes_passed: 0,
                stopped: false,
                stop_signal: Arc::new(AtomicBool::new(false)),
            };

            let mut transposition_table: TranspositionTable = TranspositionTable::with_size_mb(64);
            let mut history: Vec<u64> = Vec::new();

            let score = inner_negamax(&mut board, depth, -10_000_000, 10_000_000, &mut time, &mut transposition_table, &mut history);
            let ms = time.start.elapsed().as_millis();
            total_nodes += time.nodes_passed;

            println!(
                "{:<20} | nodes: {:>10} | time: {:>5} ms | score: {}",
                name, time.nodes_passed, ms, score
            );
        }

        let total_ms = total_start.elapsed().as_millis().max(1);
        let nps = (total_nodes as u128 * 1000) / total_ms;
        println!("---------------------------------------------------------------");
        println!(
            "TOTAL                | nodes: {:>10} | time: {:>5} ms | {} NPS\n",
            total_nodes, total_ms, nps
        );
    }

    fn run_qsearch(fen: &str) -> (i32, i32, u64) {
        let mut board = GameState::fen(fen);
        let original_board = board;
        let static_eval = evaluate(&board);
        let mut history: Vec<u64> = Vec::new();

        let mut time = TimeManagement {
            limit: Duration::MAX,
            start: Instant::now(),
            nodes_passed: 0,
            stopped: false,
            stop_signal: Arc::new(AtomicBool::new(false)),
        };

        let score = quiescence_search(
            &mut board,
            -10_000_000,
            10_000_000,
            &mut time,
            &mut history,
            0,
        );

        // (The search did not modify the original state)
        assert_eq!(board, original_board);
        assert!(history.is_empty());
        assert!(!time.stopped);

        (score, static_eval, time.nodes_passed)
    }

    #[test]
    fn test_qsearch_quiet_position() {
        let (score, static_eval, _) = run_qsearch(
            "7k/8/8/8/8/8/8/3Q2K1 w - - 0 1"
        );

        assert_eq!(score, static_eval);
    }

    #[test]
    fn test_qsearch_stand_pat() {
        // Capturing the rook would lose the queen to a pawn
        let (score, static_eval, _) = run_qsearch(
            "7k/8/4p3/3r4/8/8/8/3Q2K1 w - - 0 1"
        );

        assert_eq!(score, static_eval);
    }

    #[test]
    fn test_qsearch_profitable_capture() {
        // The white queen can capture an undefended rook
        let (score, static_eval, _) = run_qsearch(
            "7k/8/8/3r4/8/8/8/3Q2K1 w - - 0 1"
        );

        assert!(score > static_eval);
    }

    #[test]
    fn test_qsearch_checkmate() {
        let (score, _, _) = run_qsearch(
            "7k/6Q1/5K2/8/8/8/8/8 b - - 0 1"
        );

        assert_eq!(score, -100_000);
    }

    #[test]
    fn test_qsearch_stalemate() {
        let (score, _, _) = run_qsearch(
            "7k/5Q2/6K1/8/8/8/8/8 b - - 0 1"
        );

        assert_eq!(score, 0);
    }

    #[test]
    fn test_qsearch_check_evasion() {
        // White is in check and must make a quiet king move
        let (score, _, nodes) = run_qsearch(
            "k6r/8/8/8/8/8/8/7K w - - 0 1"
        );

        assert!(nodes > 1);
        assert!(score > -100_000);
    }


    #[test]
    #[ignore]
    fn profile_search() {
        for _ in 0..25 {
            bench_move_ordering();
        }
    }
}