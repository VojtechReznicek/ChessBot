//! Universal Chess Interface (UCI) communication.
//!
//! Handles position setup, search commands and search cancellation.
//! Search runs on a separate worker thread so the engine can
//! continue receiving commands while searching.
//!
//! The optional --ascii mode provides console debugging output.
//!
//! # References
//! - <https://chessprogramming.org/UCI>

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};

use crate::board::{GameState, SideToMove, index_to_algebraic};
use crate::eval::evaluate;
use crate::movegen::{Flag, Move};
use crate::search::{root_negamax, SearchInfo};
use crate::tt::TranspositionTable;

pub fn parse_uci(
    input: &[String],
    board: &mut GameState,
    ascii_mode: bool,
    transposition_table: &mut Option<TranspositionTable>,
    history: &mut Vec<u64>,
    search_thread: &mut Option<JoinHandle<TranspositionTable>>,
    stop_signal: &mut Arc<AtomicBool>,
) {
    if input.is_empty() {
        return;
    }
    match input[0].as_str() {
        "uci" => {
            println!("id name ChessBot");
            println!("id author VojtechReznicek");
            println!("uciok");
        }
        "isready" => {
            println!("readyok")
        }
        "position" => {
            stop_search(search_thread, transposition_table, stop_signal);
            history.clear();
            let moves_index = input.iter().position(|txt| txt == "moves");

            if input.get(1).map(|s| s.as_str()) == Some("startpos") {
                *board = GameState::new();
            } else if input.get(1).map(|s| s.as_str()) == Some("fen") {
                let fen_end = moves_index.unwrap_or(input.len());
                *board = GameState::fen(&input[2..fen_end].join(" "));
            }

            if let Some(idx) = moves_index {
                board.make_uci_moves(&input[idx + 1..], history);
            }

            if ascii_mode {
                print_board(board);
            }
        }
        "go" => {
            stop_search(search_thread, transposition_table, stop_signal);

            if ascii_mode {
                let moves = crate::movegen::generate_moves(board);
                println!(
                    "Position's value for the player on the move: {}",
                    evaluate(board)
                );
                if board.side_to_move == SideToMove::White {
                    println!("(it's a white move)\n");
                } else {
                    println!("(it's a black move)\n");
                }

                print_generated_moves(&moves);
            }

            let mut limit: u64 = 0;
            let mut increment: u64 = 0;
            let mut depth: Option<i8> = None;
            let infinite = input.iter().any(|txt| txt == "infinite");
            if board.side_to_move == SideToMove::White {
                for (i, txt) in input.iter().enumerate() {
                    if txt == "wtime" {
                        limit = input[i + 1].parse::<u64>().unwrap();
                    }
                    if txt == "winc" {
                        increment = input[i + 1].parse::<u64>().unwrap();
                    }
                }
            } else {
                for (i, txt) in input.iter().enumerate() {
                    if txt == "btime" {
                        limit = input[i + 1].parse::<u64>().unwrap();
                    }
                    if txt == "binc" {
                        increment = input[i + 1].parse::<u64>().unwrap();
                    }
                }
            }
            if limit == 0 && increment == 0 {
                for (i, txt) in input.iter().enumerate() {
                    if txt == "depth" {
                        depth = Some(input[i + 1].parse::<i8>().unwrap());
                    }
                }
            }

            let mut search_board = *board;
            let mut search_history = history.clone();
            let mut search_tt = transposition_table.take().unwrap();
            *stop_signal = Arc::new(AtomicBool::new(false));
            let worker_stop = Arc::clone(stop_signal);

            *search_thread = Some(thread::spawn(move || {
                if let Some(best_move) = root_negamax(
                    &mut search_board,
                    depth,
                    limit,
                    increment,
                    &mut search_tt,
                    &mut search_history,
                    worker_stop,
                    infinite,
                    report_info,
                ) {
                    let from_sq = index_to_algebraic(best_move.from);
                    let to_sq = index_to_algebraic(best_move.to);

                    let flag_char = match best_move.flag {
                        Flag::PromoteQueen | Flag::PromoteQueenCapture => "q",
                        Flag::PromoteRook | Flag::PromoteRookCapture => "r",
                        Flag::PromoteBishop | Flag::PromoteBishopCapture => "b",
                        Flag::PromoteKnight | Flag::PromoteKnightCapture => "n",
                        _ => "",
                    };

                    println!("bestmove {}{}{}", from_sq, to_sq, flag_char);
                } else {
                    // checkmate
                    println!("bestmove (none)");
                }

                search_tt
            }));
        }
        "stop" => stop_signal.store(true, Ordering::Relaxed),
        "ucinewgame" => {
            stop_search(search_thread, transposition_table, stop_signal);
            transposition_table.as_mut().unwrap().clear();
            history.clear();
        }
        "quit" => {
            stop_search(search_thread, transposition_table, stop_signal);
            std::process::exit(0)
        }
        _ => {}
    }
}

pub fn get_input() -> Vec<String> {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    input.split_whitespace().map(|s| s.to_string()).collect()
}

fn stop_search(
    search_thread: &mut Option<JoinHandle<TranspositionTable>>,
    transposition_table: &mut Option<TranspositionTable>,
    stop_signal: &Arc<AtomicBool>,
) {
    if let Some(worker) = search_thread.take() {
        stop_signal.store(true, Ordering::Relaxed);
        *transposition_table = Some(worker.join().unwrap());
    }
}

pub fn print_generated_moves(moves: &Vec<Move>) {
    println!("--- Generated {} pseudo-legal moves ---", moves.len());
    for m in moves {
        let from_sq = index_to_algebraic(m.from);
        let to_sq = index_to_algebraic(m.to);

        let flag_suffix = match m.flag {
            Flag::Normal => "",
            Flag::CastleKingside => " [CastleKingside]",
            Flag::CastleQueenside => " [CastleQueenside]",
            Flag::DoublePush => " [DoublePush]",
            Flag::Capture => " [Capture]",
            Flag::PromoteQueen => " [PromoteQueen]",
            Flag::PromoteRook => " [PromoteRook]",
            Flag::PromoteBishop => " [PromoteBishop]",
            Flag::PromoteKnight => " [PromoteKnight]",
            Flag::PromoteQueenCapture => " [PromoteQueenCapture]",
            Flag::PromoteRookCapture => " [PromoteRookCapture]",
            Flag::PromoteBishopCapture => " [PromoteBishopCapture]",
            Flag::PromoteKnightCapture => " [PromoteKnightCapture]",
            Flag::EnPassant => " [EnPassant]",
        };

        println!("{}{}{}", from_sq, to_sq, flag_suffix);
    }
}

pub fn print_board(board: &GameState) {
    println!("  a b c d e f g h");

    let piece_chars = ['P', 'N', 'B', 'R', 'Q', 'K', 'p', 'n', 'b', 'r', 'q', 'k'];

    for row in (0..8).rev() {
        print!("{} ", row + 1);
        for col in 0..8 {
            let index = row * 8 + col;
            let mask = 1u64 << index;
            let mut current_piece = '.';

            for i in 0..12 {
                if (board.bitboards[i] & mask) != 0 {
                    current_piece = piece_chars[i];
                    break;
                }
            }
            print!("{} ", current_piece);
        }
        println!();
    }
    println!();
}



fn report_info(info: SearchInfo) {
    let ms = info.elapsed.as_millis();
    let nps = (info.nodes as u128 * 1_000_000_000)
        / info.elapsed.as_nanos().max(1);

    if info.score.abs() < 100_000 {
        println!(
            "info depth {} seldepth {} score cp {} nodes {} time {} nps {}",
            info.depth, info.seldepth, info.score, info.nodes, ms, nps
        );
    } else {
        println!(
            "info depth {} seldepth {} nodes {} time {} nps {}",
            info.depth, info.seldepth, info.nodes, ms, nps
        );
    }
}
