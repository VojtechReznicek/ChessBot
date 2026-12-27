//! Search correctness tests and performance benchmarks.
//!
//! Tests quiescence search, stand pat, tactical captures,
//! check evasions, checkmate and stalemate.
//!
//! Also provides fixed-depth benchmarks and a repeated
//! workload for CPU profiling.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use crate::board::GameState;
use crate::eval::evaluate;
use crate::movegen::{Flag, Move};
use crate::search::history::HistoryTable;
use crate::search::killers::{KillerMoves, MAX_PLY, store_killer};
use crate::tt::TranspositionTable;

use super::negamax::inner_negamax;
use super::quiescence::quiescence_search;
use super::time::TimeManagement;

#[test]
fn bench_move_ordering() {
    let positions = [
        (
            "Startpos",
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        ),
        (
            "Kiwipete (tactical)",
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        ),
        (
            "Middlegame",
            "r2q1rk1/pP1p2pp/Q4n2/bbp1p3/Np6/1B3NBn/pPPP1PPP/R3K2R b KQ - 0 1",
        ),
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
            seldepth: 0,
        };

        let mut transposition_table: TranspositionTable = TranspositionTable::with_size_mb(64);
        let mut history: Vec<u64> = Vec::new();
        let mut killers: KillerMoves = [[None; 2]; MAX_PLY];
        let mut histpry_table: HistoryTable = [[[0; 64]; 64]; 2];

        let score = inner_negamax(
            &mut board,
            depth,
            -10_000_000,
            10_000_000,
            &mut time,
            &mut transposition_table,
            &mut history,
            0,
            &mut killers,
            &mut histpry_table,
        );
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
        seldepth: 0,
    };

    let score = quiescence_search(
        &mut board,
        -10_000_000,
        10_000_000,
        &mut time,
        &mut history,
        0,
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
    let (score, static_eval, _) = run_qsearch("7k/8/8/8/8/8/8/3Q2K1 w - - 0 1");

    assert_eq!(score, static_eval);
}

#[test]
fn test_qsearch_stand_pat() {
    // Capturing the rook would lose the queen to a pawn
    let (score, static_eval, _) = run_qsearch("7k/8/4p3/3r4/8/8/8/3Q2K1 w - - 0 1");

    assert_eq!(score, static_eval);
}

#[test]
fn test_qsearch_profitable_capture() {
    // The white queen can capture an undefended rook
    let (score, static_eval, _) = run_qsearch("7k/8/8/3r4/8/8/8/3Q2K1 w - - 0 1");

    assert!(score > static_eval);
}

#[test]
fn test_qsearch_checkmate() {
    let (score, _, _) = run_qsearch("7k/6Q1/5K2/8/8/8/8/8 b - - 0 1");

    assert_eq!(score, -100_000);
}

#[test]
fn test_qsearch_stalemate() {
    let (score, _, _) = run_qsearch("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1");

    assert_eq!(score, 0);
}

#[test]
fn test_qsearch_check_evasion() {
    // White is in check and must make a quiet king move
    let (score, _, nodes) = run_qsearch("k6r/8/8/8/8/8/8/7K w - - 0 1");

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

fn create_move(from: u8, to: u8, flag: Flag) -> Move {
    Move { from, to, flag }
}

#[test]
fn test_store_killer() {
    let mut killers = [[None; 2]; MAX_PLY];
    let mov = create_move(6, 21, Flag::Normal);

    store_killer(&mut killers, 4, mov);

    assert!(killers[4][0] == Some(mov));
    assert!(killers[4][1].is_none());
    assert!(killers[3][0].is_none());
    assert!(killers[5][0].is_none());
}

#[test]
fn test_killer_replacement() {
    let mut killers = [[None; 2]; MAX_PLY];

    let first = create_move(6, 21, Flag::Normal);
    let second = create_move(1, 18, Flag::Normal);
    let third = create_move(12, 28, Flag::DoublePush);

    store_killer(&mut killers, 4, first);
    store_killer(&mut killers, 4, second);
    store_killer(&mut killers, 4, third);

    assert!(killers[4][0] == Some(third));
    assert!(killers[4][1] == Some(second));
}

#[test]
fn test_duplicate_killer() {
    let mut killers = [[None; 2]; MAX_PLY];

    let first = create_move(6, 21, Flag::Normal);
    let second = create_move(1, 18, Flag::Normal);

    store_killer(&mut killers, 4, first);
    store_killer(&mut killers, 4, second);
    store_killer(&mut killers, 4, second);

    assert!(killers[4][0] == Some(second));
    assert!(killers[4][1] == Some(first));

    store_killer(&mut killers, 4, first);

    assert!(killers[4][0] == Some(first));
    assert!(killers[4][1] == Some(second));
}
