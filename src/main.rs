//! Entry point of the chess engine.
//!
//! Initializes the game state, transposition table and UCI
//! command loop. Manages the lifetime of the search worker thread.

mod board;
mod eval;
mod movegen;
mod search;
mod tt;
mod uci;
mod zobrist;

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::thread::JoinHandle;

use crate::board::GameState;
use crate::tt::TranspositionTable;
use crate::uci::get_input;

fn main() {
    let mut transposition_table = Some(TranspositionTable::with_size_mb(64));
    let mut search_thread: Option<JoinHandle<TranspositionTable>> = None;
    let mut stop_signal = Arc::new(AtomicBool::new(false));
    let args = std::env::args().collect::<Vec<String>>();
    let mut ascii_mode = false;
    for i in 1..args.len() {
        if args[i] == "--ascii" {
            ascii_mode = true;
        }
    }

    let mut board = GameState::new();
    let mut history: Vec<u64> = Vec::new();

    loop {
        let input = get_input();

        if input.is_empty() {
            continue;
        }
        uci::parse_uci(
            &input,
            &mut board,
            ascii_mode,
            &mut transposition_table,
            &mut history,
            &mut search_thread,
            &mut stop_signal,
        );
    }
}

/*
position startpos moves e2e4 a7a6 g1f3 b7b6 f1c4 h7h6
position startpos moves d2d4 a7a6 b1c3 b7b6 c1f4 h7h6 d1d2 g7g6
*/
