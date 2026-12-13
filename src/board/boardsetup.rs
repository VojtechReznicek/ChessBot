//! Board initialization and position setup.
//!
//! Creates the starting position, parses FEN strings and applies
//! UCI move sequences. Initializes position hashes and game phase.
//!
//! # References
//! - <https://chessprogramming.org/Forsyth-Edwards_Notation>

use crate::zobrist::hash_position;

use super::SideToMove::{Black, White};
use super::utils::square_to_mask;
use super::{
    B, CastlingRights, GameState, K, N, P, PHASE_VALUES, Q, R, SideToMove, b, k, n, p, q, r,
};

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
        let castling_rights = CastlingRights {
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
                'N' => {
                    pieces[N] |= 1u64 << col + row * 8;
                    phase += 1
                }
                'B' => {
                    pieces[B] |= 1u64 << col + row * 8;
                    phase += 1
                }
                'R' => {
                    pieces[R] |= 1u64 << col + row * 8;
                    phase += 2
                }
                'Q' => {
                    pieces[Q] |= 1u64 << col + row * 8;
                    phase += 4
                }
                'K' => pieces[K] |= 1u64 << col + row * 8,
                'p' => pieces[p] |= 1u64 << col + row * 8,
                'n' => {
                    pieces[n] |= 1u64 << col + row * 8;
                    phase += 1
                }
                'b' => {
                    pieces[b] |= 1u64 << col + row * 8;
                    phase += 1
                }
                'r' => {
                    pieces[r] |= 1u64 << col + row * 8;
                    phase += 2
                }
                'q' => {
                    pieces[q] |= 1u64 << col + row * 8;
                    phase += 4
                }
                'k' => pieces[k] |= 1u64 << col + row * 8,
                '1'..='8' => {
                    col += i.to_digit(10).unwrap() as usize;
                    continue;
                }
                '/' => {
                    row -= 1;
                    col = 0;
                    continue;
                }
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
            phase,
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
            } else if !((b'a'..=b'h').contains(&bytes[0])
                && (b'1'..=b'8').contains(&bytes[1])
                && (b'a'..=b'h').contains(&bytes[2])
                && (b'1'..=b'8').contains(&bytes[3]))
            {
                eprintln!("Invalid move skipped: {}", m);
                continue;
            } else if m.len() == 5 && !matches!(bytes[4], b'n' | b'b' | b'r' | b'q') {
                eprintln!("Invalid move skipped: {}", m);
                continue;
            }
            history.push(self.hash);

            let from_mask = square_to_mask(&m[0..2]);
            let to_mask = square_to_mask(&m[2..4]);
            let mut captured_a_piece = false;

            let move_mask = from_mask | to_mask;

            self.en_passant_mask = 0;

            if m.len() == 5 {
                // Promoting
                for i in 0..12 {
                    if (self.bitboards[i] & to_mask) != 0 {
                        // Capture
                        self.bitboards[i] &= !to_mask;
                        self.phase -= PHASE_VALUES[i];
                        break;
                    }
                }
                if (self.bitboards[P] & from_mask) != 0 {
                    // White pawn promoting
                    self.bitboards[P] ^= from_mask;
                    let promoting_type = match m.as_bytes()[4] {
                        b'n' => N,
                        b'b' => B,
                        b'r' => R,
                        b'q' => Q,
                        _ => unreachable!(),
                    };
                    self.bitboards[promoting_type] ^= to_mask;
                    self.phase += PHASE_VALUES[promoting_type];
                } else {
                    // Black pawn promoting
                    self.bitboards[p] ^= from_mask;
                    let promoting_type = match m.as_bytes()[4] {
                        b'n' => n,
                        b'b' => b,
                        b'r' => r,
                        b'q' => q,
                        _ => unreachable!(),
                    };
                    self.bitboards[promoting_type] ^= to_mask;
                    self.phase += PHASE_VALUES[promoting_type];
                }
                self.halfmove_clock = 0;
            } else {
                // Normal move, castle, En Passant
                let is_pawn_moving =
                    (self.bitboards[P] & from_mask) != 0 || (self.bitboards[p] & from_mask) != 0;

                for i in 0..12 {
                    if (self.bitboards[i] & to_mask) != 0 {
                        // Usual capture
                        self.bitboards[i] &= !to_mask;
                        captured_a_piece = true;
                        self.halfmove_clock = 0;
                        self.phase -= PHASE_VALUES[i];
                        break;
                    }
                }

                if is_pawn_moving && m.as_bytes()[0] != m.as_bytes()[2] && !captured_a_piece {
                    // En Passant
                    let col = m.as_bytes()[2] - b'a';
                    let row = m.as_bytes()[1] - b'1';
                    let index = row * 8 + col;
                    let en_passant_capture_mask = 1u64 << index;

                    self.bitboards[p] &= !en_passant_capture_mask;
                    self.bitboards[P] &= !en_passant_capture_mask;
                }

                for i in 0..12 {
                    // The move
                    if (self.bitboards[i] & from_mask) != 0 {
                        self.bitboards[i] ^= move_mask;
                        if (i == P || i == p)
                            && from_mask
                                .trailing_zeros()
                                .abs_diff(to_mask.trailing_zeros())
                                == 16
                        {
                            if i == p {
                                self.en_passant_mask = to_mask << 8;
                            } else {
                                self.en_passant_mask = to_mask >> 8;
                            }
                        }
                        break;
                    }
                }

                match m.as_ref() {
                    // Castling
                    "e1g1" => {
                        if (self.bitboards[K] & to_mask) != 0 {
                            self.make_simple_uci_move("h1f1")
                        }
                    }
                    "e1c1" => {
                        if (self.bitboards[K] & to_mask) != 0 {
                            self.make_simple_uci_move("a1d1")
                        }
                    }
                    "e8g8" => {
                        if (self.bitboards[k] & to_mask) != 0 {
                            self.make_simple_uci_move("h8f8")
                        }
                    }
                    "e8c8" => {
                        if (self.bitboards[k] & to_mask) != 0 {
                            self.make_simple_uci_move("a8d8")
                        }
                    }
                    _ => {}
                }
                if is_pawn_moving || captured_a_piece {
                    self.halfmove_clock = 0;
                } else {
                    // nothing reset the halfmove clock
                    self.halfmove_clock += 1;
                }
            }

            match &m[0..2] {
                // Rook or King moved and lost castling rights
                "a1" => self.castling_rights.white_queenside = false,
                "h1" => self.castling_rights.white_kingside = false,
                "e1" => {
                    self.castling_rights.white_queenside = false;
                    self.castling_rights.white_kingside = false;
                }
                "a8" => self.castling_rights.black_queenside = false,
                "h8" => self.castling_rights.black_kingside = false,
                "e8" => {
                    self.castling_rights.black_queenside = false;
                    self.castling_rights.black_kingside = false;
                }
                _ => {}
            }
            match &m[2..4] {
                // Rook was captured (so it can't castle)
                "a1" => self.castling_rights.white_queenside = false,
                "h1" => self.castling_rights.white_kingside = false,
                "a8" => self.castling_rights.black_queenside = false,
                "h8" => self.castling_rights.black_kingside = false,
                _ => {}
            }

            if self.side_to_move == White {
                self.side_to_move = Black;
            } else {
                self.side_to_move = White;
            }
            self.hash = hash_position(self);
        }
    }

    /// Assist function for simply moving one piece (without capturing)
    fn make_simple_uci_move(&mut self, m: &str) {
        let from_mask = square_to_mask(&m[0..2]);
        let to_mask = square_to_mask(&m[2..4]);
        let move_mask = from_mask | to_mask;
        for i in 0..12 {
            if (self.bitboards[i] & from_mask) != 0 {
                // The move
                self.bitboards[i] ^= move_mask;
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uci_moves_keep_hash_in_sync() {
        let mut history: Vec<u64> = Vec::new();
        let mut board = GameState::new();
        let moves: Vec<String> = ["e2e4", "e7e5", "g1f3", "b8c6", "f1b5"]
            .iter()
            .map(|m| m.to_string())
            .collect();
        board.make_uci_moves(&moves, &mut history);
        assert_eq!(board.hash, hash_position(&board));
    }
}
