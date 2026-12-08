//! This module manages all the information about the current game state (chess board and some data for specific chess rules like castling, en passant etc.)
//! and also the functions for making changes on this structure.
//! The chess board is represented as 12 bitboards each for one of the 6 types of pieces for both black and white.
//! Bitboard is an u64 number where each bit is one square on the board and 1 means the square is occupied by the specific piece, otherwise it's empty.
//! This lets me use masks and superfast bitwise operations for moving the pieces (deleting and/or appending them on the board)

#![allow(non_upper_case_globals)]

use crate::board::SideToMove::{Black, White};
use crate::movegen::{Flag, Move, FILE_A, FILE_H};
use crate::movespreloader::{EAST_ATTACKS, KING_ATTACKS, KNIGHT_ATTACKS, NORTH_ATTACKS, NORTH_EAST_ATTACKS, NORTH_WEST_ATTACKS, SOUTH_ATTACKS, SOUTH_EAST_ATTACKS, SOUTH_WEST_ATTACKS, WEST_ATTACKS};
use crate::zobrist::{hash_position, KEYS, castling_key, en_passant_key};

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
pub const PHASE_VALUES: [u8; 12] = [
    0, 1, 1, 2, 4, 0,
    0, 1, 1, 2, 4, 0,
];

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

impl GameState {

    /// Constructor for the "position startpos" case
    pub fn new() -> Self {
        let mut pieces = [0; 12];

        pieces[P] = 0x0000_0000_0000_ff00;
        pieces[N] = 0x0000_0000_0000_0042;
        pieces[B] = 0x0000_0000_0000_0024;
        pieces[R] = 0x0000_0000_0000_0081;
        pieces[Q] = 0x0000_0000_0000_0008;
        pieces[K] = 0x0000_0000_0000_0010;

        pieces[p] = 0x00ff_0000_0000_0000;
        pieces[n] = 0x4200_0000_0000_0000;
        pieces[b] = 0x2400_0000_0000_0000;
        pieces[r] = 0x8100_0000_0000_0000;
        pieces[q] = 0x0800_0000_0000_0000;
        pieces[k] = 0x1000_0000_0000_0000;

        let side_to_move = White;
        let castling_rights = CastlingRights{
            white_queenside: true,
            white_kingside: true,
            black_queenside: true,
            black_kingside: true,
        };
        let halfmove_clock = 0;
        let en_passant_mask = 0;
        let mut state = Self {
            bitboards: pieces,
            side_to_move,
            castling_rights,
            halfmove_clock,
            en_passant_mask,
            hash: 0,
            phase: 24,
        };

        state.hash = hash_position(&state);
        state
    }

    /// Constructor for the "position fen <fenstring>" case
    pub fn fen(fenstring: &str) -> Self {
        let mut parts = fenstring.split_whitespace();
        let board_part = parts.next().unwrap();
        let turn_part = parts.next().unwrap();
        let castling_part = parts.next().unwrap();
        let ep_part = parts.next().unwrap();
        let halfmove_part = parts.next().unwrap_or("0");

        let mut pieces = [0; 12];
        let mut row: usize = 7;
        let mut col: usize = 0;
        let mut phase: u8 = 0;
        for i in board_part.chars() {
            match i {
                'P' => pieces[P] |= 1u64 << col + row * 8,
                'N' => { pieces[N] |= 1u64 << col + row * 8; phase += 1 },
                'B' => { pieces[B] |= 1u64 << col + row * 8; phase += 1 },
                'R' => { pieces[R] |= 1u64 << col + row * 8; phase += 2 },
                'Q' => { pieces[Q] |= 1u64 << col + row * 8; phase += 4 },
                'K' => pieces[K] |= 1u64 << col + row * 8,
                'p' => pieces[p] |= 1u64 << col + row * 8,
                'n' => { pieces[n] |= 1u64 << col + row * 8; phase += 1 },
                'b' => { pieces[b] |= 1u64 << col + row * 8; phase += 1 },
                'r' => { pieces[r] |= 1u64 << col + row * 8; phase += 2 },
                'q' => { pieces[q] |= 1u64 << col + row * 8; phase += 4 },
                'k' => pieces[k] |= 1u64 << col + row * 8,
                '1'..='8' => {col += i.to_digit(10).unwrap() as usize; continue},
                '/' => {row -= 1; col = 0; continue},
                _ => panic!("Invalid fen string (board part)!"),
            };
            col += 1;
        }

        let side_to_move: SideToMove = match turn_part {
            "w" => White,
            "b" => Black,
            _ => panic!("Invalid fen string (turn part)!"),
        };

        let castling_rights = CastlingRights {
            white_kingside: castling_part.contains('K'),
            white_queenside: castling_part.contains('Q'),
            black_kingside: castling_part.contains('k'),
            black_queenside: castling_part.contains('q'),
        };

        let en_passant_mask = if ep_part == "-" {
            0
        } else {
            square_to_mask(ep_part)
        };

        let halfmove_clock = halfmove_part.parse::<u8>().unwrap();

        let mut state = Self {
            bitboards: pieces,
            side_to_move,
            castling_rights,
            halfmove_clock,
            en_passant_mask,
            hash: 0,
            phase
        };

        state.hash = hash_position(&state);
        state
    }


    pub fn make_uci_moves(&mut self, moves: &[String], history: &mut Vec<u64>) {
        for m in moves {
            let bytes = m.as_bytes();
            if m.len() != 4 && m.len() != 5 {
                eprintln!("Invalid move skipped: {}", m);
                continue;
            } else if !((b'a'..=b'h').contains(&bytes[0]) && (b'1'..=b'8').contains(&bytes[1]) && (b'a'..=b'h').contains(&bytes[2]) && (b'1'..=b'8').contains(&bytes[3])) {
                eprintln!("Invalid move skipped: {}", m);
                continue;
            } else if m.len() == 5
                && !matches!(bytes[4], b'n' | b'b' | b'r' | b'q')
            {
                eprintln!("Invalid move skipped: {}", m);
                continue;
            }
            history.push(self.hash);

            let from_mask = square_to_mask(&m[0..2]);
            let to_mask = square_to_mask(&m[2..4]);
            let mut captured_a_piece = false;

            let move_mask = from_mask | to_mask;

            self.en_passant_mask = 0;

            if m.len() == 5 {  // Promoting
                for i in 0..12 {
                    if (self.bitboards[i] & to_mask) != 0 {   // Capture
                        self.bitboards[i] &= !to_mask;
                        self.phase -= PHASE_VALUES[i];
                        break;
                    }
                }
                if (self.bitboards[P] & from_mask) != 0 { // White pawn promoting
                    self.bitboards[P] ^= from_mask;
                    let promoting_type = match m.as_bytes()[4] {
                        b'n' => N,
                        b'b' => B,
                        b'r' => R,
                        b'q' => Q,
                        _ => unreachable!()
                    };
                    self.bitboards[promoting_type] ^= to_mask;
                    self.phase += PHASE_VALUES[promoting_type];
                } else {    // Black pawn promoting
                    self.bitboards[p] ^= from_mask;
                    let promoting_type = match m.as_bytes()[4] {
                        b'n' => n,
                        b'b' => b,
                        b'r' => r,
                        b'q' => q,
                        _ => unreachable!()
                    };
                    self.bitboards[promoting_type] ^= to_mask;
                    self.phase += PHASE_VALUES[promoting_type];
                }
                self.halfmove_clock = 0;
            } else {  // Normal move, castle, En Passant
                let is_pawn_moving = (self.bitboards[P] & from_mask) != 0 || (self.bitboards[p] & from_mask) != 0;

                for i in 0..12 {
                    if (self.bitboards[i] & to_mask) != 0 {   // Usual capture
                        self.bitboards[i] &= !to_mask;
                        captured_a_piece = true;
                        self.halfmove_clock = 0;
                        self.phase -= PHASE_VALUES[i];
                        break;
                    }
                }

                if is_pawn_moving && m.as_bytes()[0] != m.as_bytes()[2] && !captured_a_piece { // En Passant
                    let col = m.as_bytes()[2] - b'a';
                    let row = m.as_bytes()[1] - b'1';
                    let index = row * 8 + col;
                    let en_passant_capture_mask = 1u64 << index;

                    self.bitboards[p] &= !en_passant_capture_mask;
                    self.bitboards[P] &= !en_passant_capture_mask;
                }

                for i in 0..12 { // The move
                    if (self.bitboards[i] & from_mask) != 0 {
                        self.bitboards[i] ^= move_mask;
                        if (i == P || i == p) && from_mask.trailing_zeros().abs_diff(to_mask.trailing_zeros()) == 16 {
                            if i == p {
                                self.en_passant_mask = to_mask << 8;
                            } else {
                                self.en_passant_mask = to_mask >> 8;
                            }
                        }
                        break;
                    }
                }

                match m.as_ref() {  // Castling
                    "e1g1" => if (self.bitboards[K] & to_mask) != 0 { self.make_simple_uci_move("h1f1") },
                    "e1c1" => if (self.bitboards[K] & to_mask) != 0 { self.make_simple_uci_move("a1d1") },
                    "e8g8" => if (self.bitboards[k] & to_mask) != 0 { self.make_simple_uci_move("h8f8") },
                    "e8c8" => if (self.bitboards[k] & to_mask) != 0 { self.make_simple_uci_move("a8d8") },
                    _ => {}
                }
                if is_pawn_moving || captured_a_piece {
                    self.halfmove_clock = 0;
                } else { // nothing reset the halfmove clock
                    self.halfmove_clock += 1;
                }
            }

            match &m[0..2] { // Rook or King moved and lost castling rights
                "a1" => self.castling_rights.white_queenside = false,
                "h1" => self.castling_rights.white_kingside = false,
                "e1" => {
                    self.castling_rights.white_queenside = false;
                    self.castling_rights.white_kingside = false;
                },
                "a8" => self.castling_rights.black_queenside = false,
                "h8" => self.castling_rights.black_kingside = false,
                "e8" => {
                    self.castling_rights.black_queenside = false;
                    self.castling_rights.black_kingside = false;
                }
                _ => {}
            }
            match &m[2..4] { // Rook was captured (so it can't castle)
                "a1" => self.castling_rights.white_queenside = false,
                "h1" => self.castling_rights.white_kingside = false,
                "a8" => self.castling_rights.black_queenside = false,
                "h8" => self.castling_rights.black_kingside = false,
                _ => {}
            }

            if self.side_to_move == White { self.side_to_move = Black; } else { self.side_to_move = White; }
            self.hash = hash_position(self);
        }
    }

    /// Assist function for simply moving one piece (without capturing)
    fn make_simple_uci_move(&mut self, m: &str) {
        let from_mask = square_to_mask(&m[0..2]);
        let to_mask = square_to_mask(&m[2..4]);
        let move_mask = from_mask | to_mask;
        for i in 0..12 {
            if (self.bitboards[i] & from_mask) != 0 {  // The move
                self.bitboards[i] ^= move_mask;
                break;
            }
        }
    }

    pub fn make_move(&mut self, mov: Move) -> Undo {
        let from_mask: u64 = 1u64 << mov.from;
        let to_mask: u64 = 1u64 << mov.to;
        let move_mask = from_mask | to_mask;
        let friendly_pieces_indexes: [usize; 6];
        let enemy_pieces_indexes: [usize; 6];
        let mut was_pawn_move = false;

        // For unmake:
        let old_castling_rights = self.castling_rights;
        let old_en_passant_mask = self.en_passant_mask;
        let old_halfmove_clock = self.halfmove_clock;
        let old_hash = self.hash;
        let mut captured_piece = None;
        let old_phase = self.phase;
        //

        // Deleting old castling and en passant
        self.hash ^= castling_key(old_castling_rights);
        self.hash ^= en_passant_key(old_en_passant_mask);

        self.en_passant_mask = 0;
        if self.side_to_move == White {
            friendly_pieces_indexes = [0, 1, 2, 3, 4, 5];
            enemy_pieces_indexes = [6, 7, 8, 9, 10, 11];
        } else {
            friendly_pieces_indexes = [6, 7, 8, 9, 10, 11];
            enemy_pieces_indexes = [0, 1, 2, 3, 4, 5];
        };

        if mov.flag == Flag::Normal {
            for i in friendly_pieces_indexes {
                if (self.bitboards[i] & from_mask) != 0 {
                    self.bitboards[i] ^= move_mask;
                    self.hash ^= KEYS.pieces[i][from_mask.trailing_zeros() as usize];
                    self.hash ^= KEYS.pieces[i][to_mask.trailing_zeros() as usize];
                    if i == P || i == p { was_pawn_move = true; }
                    break;
                }
            }
            self.halfmove_clock += 1;
            if was_pawn_move { self.halfmove_clock = 0; }
        }
        else if mov.flag == Flag::DoublePush { // Pawns only
            if self.side_to_move == White {
                self.bitboards[P] ^= move_mask;
                self.en_passant_mask = to_mask >> 8;
                self.hash ^= KEYS.pieces[P][from_mask.trailing_zeros() as usize];
                self.hash ^= KEYS.pieces[P][to_mask.trailing_zeros() as usize];
            } else {
                self.bitboards[p] ^= move_mask;
                self.en_passant_mask = to_mask << 8;
                self.hash ^= KEYS.pieces[p][from_mask.trailing_zeros() as usize];
                self.hash ^= KEYS.pieces[p][to_mask.trailing_zeros() as usize];
            }
            self.halfmove_clock = 0;
            self.hash ^= en_passant_key(self.en_passant_mask);
        }
        else if mov.flag == Flag::Capture {
            for i in enemy_pieces_indexes { // Capture
                if (self.bitboards[i] & to_mask) != 0 {
                    self.bitboards[i] ^= to_mask;
                    self.hash ^= KEYS.pieces[i][to_mask.trailing_zeros() as usize];
                    captured_piece = Some(i);
                    self.phase -= PHASE_VALUES[i];
                    break;
                }
            }

            if captured_piece.is_none() {
                panic!("Fatal: Move from {} to {} is flagged as Capture, but there is no enemy on the square!", mov.from, mov.to);
            }

            for i in friendly_pieces_indexes { // Move
                if (self.bitboards[i] & from_mask) != 0 {
                    self.bitboards[i] ^= move_mask;
                    self.hash ^= KEYS.pieces[i][from_mask.trailing_zeros() as usize];
                    self.hash ^= KEYS.pieces[i][to_mask.trailing_zeros() as usize];
                    break;
                }
            }
            self.halfmove_clock = 0;
        }
        else if mov.flag == Flag::EnPassant {
            if self.side_to_move == White {
                let cap_sq = (to_mask >> 8).trailing_zeros() as usize;
                self.bitboards[P] ^= move_mask;
                self.bitboards[p] ^= 1u64 << cap_sq;
                self.hash ^= KEYS.pieces[P][from_mask.trailing_zeros() as usize];
                self.hash ^= KEYS.pieces[P][to_mask.trailing_zeros() as usize];
                self.hash ^= KEYS.pieces[p][cap_sq];
            } else {
                let cap_sq = (to_mask << 8).trailing_zeros() as usize;
                self.bitboards[p] ^= move_mask;
                self.bitboards[P] ^= 1u64 << cap_sq;
                self.hash ^= KEYS.pieces[p][from_mask.trailing_zeros() as usize];
                self.hash ^= KEYS.pieces[p][to_mask.trailing_zeros() as usize];
                self.hash ^= KEYS.pieces[P][cap_sq];
            }
            self.halfmove_clock = 0;
        }
        else if mov.flag == Flag::CastleKingside {
            if self.side_to_move == White {
                let white_kingside_castle_mask: u64 = 0xA0; // h1 (7) a f1 (5)
                self.bitboards[K] ^= move_mask;
                self.bitboards[R] ^= white_kingside_castle_mask;
                self.hash ^= KEYS.pieces[K][from_mask.trailing_zeros() as usize];
                self.hash ^= KEYS.pieces[K][to_mask.trailing_zeros() as usize];
                self.hash ^= KEYS.pieces[R][7];
                self.hash ^= KEYS.pieces[R][5];
                self.castling_rights.white_kingside = false;
                self.castling_rights.white_queenside = false;
            } else {
                let black_kingside_castle_mask: u64 = 0xA000_0000_0000_0000; // h8 (63) a f8 (61)
                self.bitboards[k] ^= move_mask;
                self.bitboards[r] ^= black_kingside_castle_mask;
                self.hash ^= KEYS.pieces[k][from_mask.trailing_zeros() as usize];
                self.hash ^= KEYS.pieces[k][to_mask.trailing_zeros() as usize];
                self.hash ^= KEYS.pieces[r][63];
                self.hash ^= KEYS.pieces[r][61];
                self.castling_rights.black_kingside = false;
                self.castling_rights.black_queenside = false;
            }
            self.halfmove_clock += 1;
        }
        else if mov.flag == Flag::CastleQueenside {
            if self.side_to_move == White {
                let white_queenside_castle_mask: u64 = 0x09; // a1 (0) a d1 (3)
                self.bitboards[K] ^= move_mask;
                self.bitboards[R] ^= white_queenside_castle_mask;
                self.hash ^= KEYS.pieces[K][from_mask.trailing_zeros() as usize];
                self.hash ^= KEYS.pieces[K][to_mask.trailing_zeros() as usize];
                self.hash ^= KEYS.pieces[R][0];
                self.hash ^= KEYS.pieces[R][3];
                self.castling_rights.white_queenside = false;
            } else {
                let black_queenside_castle_mask: u64 = 0x0900_0000_0000_0000; // a8 (56) a d8 (59)
                self.bitboards[k] ^= move_mask;
                self.bitboards[r] ^= black_queenside_castle_mask;
                self.hash ^= KEYS.pieces[k][from_mask.trailing_zeros() as usize];
                self.hash ^= KEYS.pieces[k][to_mask.trailing_zeros() as usize];
                self.hash ^= KEYS.pieces[r][56];
                self.hash ^= KEYS.pieces[r][59];
                self.castling_rights.black_queenside = false;
            }
            self.halfmove_clock += 1;
        }
        else if mov.flag == Flag::PromoteBishop || mov.flag == Flag::PromoteKnight || mov.flag == Flag::PromoteRook || mov.flag == Flag::PromoteQueen
            || mov.flag == Flag::PromoteBishopCapture || mov.flag == Flag::PromoteKnightCapture || mov.flag == Flag::PromoteRookCapture || mov.flag == Flag::PromoteQueenCapture
        {
            if mov.flag == Flag::PromoteBishopCapture || mov.flag == Flag::PromoteKnightCapture || mov.flag == Flag::PromoteRookCapture || mov.flag == Flag::PromoteQueenCapture {
                for i in enemy_pieces_indexes {
                    if (self.bitboards[i] & to_mask) != 0 { // Capture
                        self.bitboards[i] ^= to_mask;
                        captured_piece = Some(i);
                        self.hash ^= KEYS.pieces[i][to_mask.trailing_zeros() as usize];
                        self.phase -= PHASE_VALUES[i];
                        break;
                    }
                }
            }
            if self.side_to_move == White {

                self.bitboards[P] ^= from_mask;
                self.hash ^= KEYS.pieces[P][from_mask.trailing_zeros() as usize];
                let i = match mov.flag {
                    Flag::PromoteBishop | Flag::PromoteBishopCapture => B,
                    Flag::PromoteKnight | Flag::PromoteKnightCapture => N,
                    Flag::PromoteRook | Flag::PromoteRookCapture => R,
                    Flag::PromoteQueen | Flag::PromoteQueenCapture => Q,
                    _ => unreachable!(),
                };
                self.bitboards[i] ^= to_mask;
                self.phase += PHASE_VALUES[i];
                self.hash ^= KEYS.pieces[i][to_mask.trailing_zeros() as usize];
            } else {

                self.bitboards[p] ^= from_mask;
                self.hash ^= KEYS.pieces[p][from_mask.trailing_zeros() as usize];
                let i = match mov.flag {
                    Flag::PromoteBishop | Flag::PromoteBishopCapture => b,
                    Flag::PromoteKnight | Flag::PromoteKnightCapture => n,
                    Flag::PromoteRook | Flag::PromoteRookCapture => r,
                    Flag::PromoteQueen | Flag::PromoteQueenCapture => q,
                    _ => unreachable!(),
                };
                self.bitboards[i] ^= to_mask;
                self.phase += PHASE_VALUES[i];
                self.hash ^= KEYS.pieces[i][to_mask.trailing_zeros() as usize];
            }
            self.halfmove_clock = 0;
        }

        match mov.from {
            4 => { self.castling_rights.white_kingside = false; self.castling_rights.white_queenside = false; }
            60 => { self.castling_rights.black_kingside = false; self.castling_rights.black_queenside = false; }
            0 => self.castling_rights.white_queenside = false,
            7 => self.castling_rights.white_kingside = false,
            56 => self.castling_rights.black_queenside = false,
            63 => self.castling_rights.black_kingside = false,
            _ => {}
        }
        match mov.to {
            0 => self.castling_rights.white_queenside = false,
            7 => self.castling_rights.white_kingside = false,
            56 => self.castling_rights.black_queenside = false,
            63 => self.castling_rights.black_kingside = false,
            _ => {}
        }


        self.hash ^= castling_key(self.castling_rights);
        self.hash ^= KEYS.side_to_move;

        if self.side_to_move == White {
            self.side_to_move = Black;
        } else {
            self.side_to_move = White;
        }

        Undo {
            captured_piece,
            castling_rights: old_castling_rights,
            en_passant_mask: old_en_passant_mask,
            halfmove_clock: old_halfmove_clock,
            hash: old_hash,
            phase: old_phase,
        }
    }
    pub fn unmake_move(&mut self, mov: Move, undo: Undo) {
        if self.side_to_move == White {
            self.side_to_move = Black;
        }
        else {
            self.side_to_move = White;
        }
        self.castling_rights = undo.castling_rights;
        self.en_passant_mask = undo.en_passant_mask;
        self.halfmove_clock = undo.halfmove_clock;
        self.hash = undo.hash;
        let from_mask = 1u64 << mov.from;
        let to_mask = 1u64 << mov.to;
        let move_mask = from_mask | to_mask;
        let friendly_pieces_indexes: [usize; 6];



        if self.side_to_move == White {
            friendly_pieces_indexes = [0, 1, 2, 3, 4, 5];
        } else {
            friendly_pieces_indexes = [6, 7, 8, 9, 10, 11];
        };

        if mov.flag == Flag::Normal {
            for i in friendly_pieces_indexes {
                if (self.bitboards[i] & to_mask) != 0 {
                    self.bitboards[i] ^= move_mask;
                    break;
                }
            }
        }
        else if mov.flag == Flag::DoublePush { // Pawns only
            if self.side_to_move == White {
                self.bitboards[P] ^= move_mask;
            } else {
                self.bitboards[p] ^= move_mask;
            }
        }
        else if mov.flag == Flag::Capture {
            let captured = undo.captured_piece;

            for i in friendly_pieces_indexes { // Move
                if (self.bitboards[i] & to_mask) != 0 {
                    self.bitboards[i] ^= move_mask;
                    break;
                }
            }
            self.bitboards[captured.unwrap()] ^= to_mask;
        }
        else if mov.flag == Flag::EnPassant {
            for i in friendly_pieces_indexes {
                if (self.bitboards[i] & to_mask) != 0 {
                    self.bitboards[i] ^= move_mask;
                }
            }
            if self.side_to_move == White {
                self.bitboards[p] ^= to_mask >> 8;
            }
            else {
                self.bitboards[P] ^= to_mask << 8;
            }
        }
        else if mov.flag == Flag::CastleKingside {
            if self.side_to_move == White {
                let white_kingside_castle_mask: u64 = 0xA0;
                self.bitboards[K] ^= move_mask;
                self.bitboards[R] ^= white_kingside_castle_mask;
            } else {
                let black_kingside_castle_mask: u64 = 0xA000_0000_0000_0000;
                self.bitboards[k] ^= move_mask;
                self.bitboards[r] ^= black_kingside_castle_mask;
            }
        }
        else if mov.flag == Flag::CastleQueenside {
            if self.side_to_move == White {
                let white_queenside_castle_mask: u64 = 0x09;
                self.bitboards[K] ^= move_mask;
                self.bitboards[R] ^= white_queenside_castle_mask;
            } else {
                let black_queenside_castle_mask: u64 = 0x0900_0000_0000_0000;
                self.bitboards[k] ^= move_mask;
                self.bitboards[r] ^= black_queenside_castle_mask;
            }
        }
        else if mov.flag == Flag::PromoteBishop || mov.flag == Flag::PromoteKnight || mov.flag == Flag::PromoteRook || mov.flag == Flag::PromoteQueen
        || mov.flag == Flag::PromoteBishopCapture || mov.flag == Flag::PromoteKnightCapture || mov.flag == Flag::PromoteRookCapture || mov.flag == Flag::PromoteQueenCapture {
            if self.side_to_move == White {
                self.bitboards[P] ^= from_mask;
            } else {
                self.bitboards[p] ^= from_mask;
            }

            for i in friendly_pieces_indexes {
                if (self.bitboards[i] & to_mask) != 0 {
                    self.bitboards[i] ^= to_mask;
                    break;
                }
            }
            if mov.flag == Flag::PromoteBishopCapture || mov.flag == Flag::PromoteKnightCapture || mov.flag == Flag::PromoteRookCapture || mov.flag == Flag::PromoteQueenCapture {
                let captured = undo.captured_piece;
                self.bitboards[captured.unwrap()] ^= to_mask;
            }
        }

        self.phase = undo.phase;

    }

    pub fn is_attacked(&self, square: u8, attacked_by_white: bool) -> bool {
        let occupancy = self.bitboards[P] | self.bitboards[N] | self.bitboards[B] | self.bitboards[R] | self.bitboards[Q] | self.bitboards[K]
            | self.bitboards[p] | self.bitboards[n] | self.bitboards[b] | self.bitboards[r] | self.bitboards[q] | self.bitboards[k];
        let sq = square as usize;
        let sq_mask = 1u64 << square;

        let (enemy_pawns, enemy_knights, enemy_bishops, enemy_rooks, enemy_queens, enemy_king) = if attacked_by_white {
            (self.bitboards[P], self.bitboards[N], self.bitboards[B], self.bitboards[R], self.bitboards[Q], self.bitboards[K])
        } else {
            (self.bitboards[p], self.bitboards[n], self.bitboards[b], self.bitboards[r], self.bitboards[q], self.bitboards[k])
        };


        if (KNIGHT_ATTACKS[sq] & enemy_knights) != 0 { return true; }


        if (KING_ATTACKS[sq] & enemy_king) != 0 { return true; }


        if attacked_by_white {
            let pawn_attacks = ((sq_mask & !FILE_A) >> 9) | ((sq_mask & !FILE_H) >> 7);
            if (pawn_attacks & enemy_pawns) != 0 { return true; }
        } else {
            let pawn_attacks = ((sq_mask & !FILE_A) << 7) | ((sq_mask & !FILE_H) << 9);
            if (pawn_attacks & enemy_pawns) != 0 { return true; }
        }


        let north_obs = (NORTH_ATTACKS[sq] & occupancy).trailing_zeros() as usize;
        let north_ray = if north_obs != 64 { NORTH_ATTACKS[sq] ^ NORTH_ATTACKS[north_obs] } else { NORTH_ATTACKS[sq] };

        let south_zeros = (SOUTH_ATTACKS[sq] & occupancy).leading_zeros() as usize;
        let south_ray = if south_zeros != 64 { SOUTH_ATTACKS[sq] ^ SOUTH_ATTACKS[63 - south_zeros] } else { SOUTH_ATTACKS[sq] };

        let east_obs = (EAST_ATTACKS[sq] & occupancy).trailing_zeros() as usize;
        let east_ray = if east_obs != 64 { EAST_ATTACKS[sq] ^ EAST_ATTACKS[east_obs] } else { EAST_ATTACKS[sq] };

        let west_zeros = (WEST_ATTACKS[sq] & occupancy).leading_zeros() as usize;
        let west_ray = if west_zeros != 64 { WEST_ATTACKS[sq] ^ WEST_ATTACKS[63 - west_zeros] } else { WEST_ATTACKS[sq] };

        if (north_ray | south_ray | east_ray | west_ray) & (enemy_rooks | enemy_queens) != 0 {
            return true;
        }


        let north_obs = (NORTH_WEST_ATTACKS[sq] & occupancy).trailing_zeros() as usize;
        let north_west_ray = if north_obs != 64 { NORTH_WEST_ATTACKS[sq] ^ NORTH_WEST_ATTACKS[north_obs] } else { NORTH_WEST_ATTACKS[sq] };

        let north_obs = (NORTH_EAST_ATTACKS[sq] & occupancy).trailing_zeros() as usize;
        let north_east_ray = if north_obs != 64 { NORTH_EAST_ATTACKS[sq] ^ NORTH_EAST_ATTACKS[north_obs] } else { NORTH_EAST_ATTACKS[sq] };

        let south_zeros = (SOUTH_WEST_ATTACKS[sq] & occupancy).leading_zeros() as usize;
        let south_west_ray = if south_zeros != 64 { SOUTH_WEST_ATTACKS[sq] ^ SOUTH_WEST_ATTACKS[63 - south_zeros] } else { SOUTH_WEST_ATTACKS[sq] };

        let south_zeros = (SOUTH_EAST_ATTACKS[sq] & occupancy).leading_zeros() as usize;
        let south_east_ray = if south_zeros != 64 { SOUTH_EAST_ATTACKS[sq] ^ SOUTH_EAST_ATTACKS[63 - south_zeros] } else { SOUTH_EAST_ATTACKS[sq] };

        if (north_west_ray | north_east_ray | south_west_ray | south_east_ray) & (enemy_bishops | enemy_queens) != 0 {
            return true;
        }

        false
    }

    pub fn index_pos_to_piece_type(&self, index: u8) -> usize {
        let pos = 1u64 << index;
        for (i, &board) in self.bitboards.iter().enumerate() {
            if board & pos != 0 {
                return i;
            }
        }
        panic!("Nothing at this index!");
    }

}



/// Makes a bitboard with a single bit from given coordinates
pub fn square_to_mask(square: &str) -> u64 {
    let bytes = square.as_bytes();
    let col = bytes[0] - b'a';
    let row = bytes[1] - b'1';
    let index = row * 8 + col;
    1u64 << index
}


/// Converts index of a square to proper chess notation
pub fn index_to_algebraic(index: u8) -> String {
    let col = index % 8;
    let row = index / 8;

    let file = (b'a' + col) as char;
    let rank = (b'1' + row) as char;

    format!("{}{}", file, rank)
}




#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_square_and_index_conversions() {
        assert_eq!(square_to_mask("a1"), 1u64);
        assert_eq!(square_to_mask("h8"), 1u64 << 63);
        assert_eq!(index_to_algebraic(0), "a1");
        assert_eq!(index_to_algebraic(63), "h8");

        for index in 0..64 {
            let notation = index_to_algebraic(index);
            let mask = square_to_mask(&notation);
            assert_eq!(mask, 1u64 << index);
        }
    }

    #[test]
    fn test_make_and_unmake_move() {
        let moves: Vec<Move> = vec![
        Move{
            from: 12,
            to: 28,
            flag: Flag::DoublePush
        },
        Move{
            from: 11,
            to: 27,
            flag: Flag::DoublePush
        },
        Move{
            from: 1,
            to: 18,
            flag: Flag::Normal
        },
        Move{
            from: 6,
            to: 21,
            flag: Flag::Normal
        },
        Move{
            from: 6,
            to: 23,
            flag: Flag::Normal
        },
        ];


        let board2 = GameState::new();
        for mov in moves {
            let mut board1 = GameState::new();
            let undo =board1.make_move(mov);
            board1.unmake_move(mov, undo);
            assert_eq!(board1, board2);
        }

    }
    #[test]
    fn black_kingside_castle_moves_h8_rook_to_f8() {
        let mut g = GameState::new();
        g.bitboards[b] &= !(1u64 << 61); // clear f8
        g.bitboards[n] &= !(1u64 << 62); // clear g8
        g.side_to_move = Black;

        let castle = crate::movegen::generate_moves(&g)
            .into_iter()
            .find(|m| m.from == 60 && m.to == 62)
            .expect("castling to g8 should be generated");
        g.make_move(castle);

        assert_ne!(g.bitboards[r] & (1u64 << 61), 0, "rook should be on f8");
        assert_ne!(g.bitboards[r] & (1u64 << 56), 0, "a8 rook should not move");
    }

    #[test]
    fn king_move_make_unmake_restores_castling_rights() {
        let mut g = GameState::new();
        g.bitboards[P] &= !(1u64 << 12); // clear e2 so e1e2 is possible
        let before = g;

        let mov = Move { from: 4, to: 12, flag: Flag::Normal };
        let undo = g.make_move(mov);
        assert!(!g.castling_rights.white_kingside, "king moved, rights should be gone");

        g.unmake_move(mov, undo);
        assert_eq!(g, before, "unmake must restore the exact previous state");
    }

    #[test]
    fn incremental_hash_matches_full_hash_through_make_and_unmake_move() {
        let fen = "r3k2r/pppppppp/8/8/8/8/PPPPPPPP/R2K2R w KQkq - 0 1";
        let mut board = GameState::fen(fen);
        assert_eq!(board.hash, hash_position(&board));


        let moves = [
            Move { from: 4, to: 6, flag: Flag::CastleKingside },
            Move { from: 60, to: 62, flag: Flag::CastleKingside },
            Move { from: 8, to: 16, flag: Flag::Normal },
        ];

        let mut history: Vec<(Move, Undo)> = Vec::with_capacity(moves.len());
        for mov in moves {
            let undo = board.make_move(mov);
            assert_eq!(board.hash, hash_position(&board));
            history.push((mov, undo));
        }

        while let Some((mov, undo)) = history.pop() {
            board.unmake_move(mov, undo);
            assert_eq!(board.hash, hash_position(&board));
        }
        assert_eq!(board.hash, hash_position(&board));
    }

    #[test]
    fn uci_moves_keep_hash_in_sync() {
        let mut history: Vec<u64> = Vec::new();
        let mut board = GameState::new();
        let moves: Vec<String> = ["e2e4", "e7e5", "g1f3", "b8c6", "f1b5"]
            .iter().map(|m| m.to_string()).collect();
        board.make_uci_moves(&moves,  &mut history);
        assert_eq!(board.hash, hash_position(&board));
    }
}
