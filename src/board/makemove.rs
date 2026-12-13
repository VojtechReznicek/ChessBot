//! Move execution and reversal.
//!
//! Updates piece bitboards and handles captures, promotions,
//! castling and en passant.
//!
//! Zobrist hashes and game phase are maintained incrementally.
//! Undo stores the information required to restore the previous
//! position without copying the entire game state.
//!
//! # References
//! - <https://chessprogramming.org/Zobrist_Hashing>

use crate::movegen::{Flag, Move};
use crate::zobrist::{KEYS, castling_key, en_passant_key};

use super::SideToMove::{Black, White};
use super::{B, GameState, K, N, P, PHASE_VALUES, Q, R, Undo, b, k, n, p, q, r};

impl GameState {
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
                    if i == P || i == p {
                        was_pawn_move = true;
                    }
                    break;
                }
            }
            self.halfmove_clock += 1;
            if was_pawn_move {
                self.halfmove_clock = 0;
            }
        } else if mov.flag == Flag::DoublePush {
            // Pawns only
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
        } else if mov.flag == Flag::Capture {
            for i in enemy_pieces_indexes {
                // Capture
                if (self.bitboards[i] & to_mask) != 0 {
                    self.bitboards[i] ^= to_mask;
                    self.hash ^= KEYS.pieces[i][to_mask.trailing_zeros() as usize];
                    captured_piece = Some(i);
                    self.phase -= PHASE_VALUES[i];
                    break;
                }
            }

            if captured_piece.is_none() {
                panic!(
                    "Fatal: Move from {} to {} is flagged as Capture, but there is no enemy on the square!",
                    mov.from, mov.to
                );
            }

            for i in friendly_pieces_indexes {
                // Move
                if (self.bitboards[i] & from_mask) != 0 {
                    self.bitboards[i] ^= move_mask;
                    self.hash ^= KEYS.pieces[i][from_mask.trailing_zeros() as usize];
                    self.hash ^= KEYS.pieces[i][to_mask.trailing_zeros() as usize];
                    break;
                }
            }
            self.halfmove_clock = 0;
        } else if mov.flag == Flag::EnPassant {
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
        } else if mov.flag == Flag::CastleKingside {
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
        } else if mov.flag == Flag::CastleQueenside {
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
        } else if mov.flag == Flag::PromoteBishop
            || mov.flag == Flag::PromoteKnight
            || mov.flag == Flag::PromoteRook
            || mov.flag == Flag::PromoteQueen
            || mov.flag == Flag::PromoteBishopCapture
            || mov.flag == Flag::PromoteKnightCapture
            || mov.flag == Flag::PromoteRookCapture
            || mov.flag == Flag::PromoteQueenCapture
        {
            if mov.flag == Flag::PromoteBishopCapture
                || mov.flag == Flag::PromoteKnightCapture
                || mov.flag == Flag::PromoteRookCapture
                || mov.flag == Flag::PromoteQueenCapture
            {
                for i in enemy_pieces_indexes {
                    if (self.bitboards[i] & to_mask) != 0 {
                        // Capture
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
            4 => {
                self.castling_rights.white_kingside = false;
                self.castling_rights.white_queenside = false;
            }
            60 => {
                self.castling_rights.black_kingside = false;
                self.castling_rights.black_queenside = false;
            }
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
        } else {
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
        } else if mov.flag == Flag::DoublePush {
            // Pawns only
            if self.side_to_move == White {
                self.bitboards[P] ^= move_mask;
            } else {
                self.bitboards[p] ^= move_mask;
            }
        } else if mov.flag == Flag::Capture {
            let captured = undo.captured_piece;

            for i in friendly_pieces_indexes {
                // Move
                if (self.bitboards[i] & to_mask) != 0 {
                    self.bitboards[i] ^= move_mask;
                    break;
                }
            }
            self.bitboards[captured.unwrap()] ^= to_mask;
        } else if mov.flag == Flag::EnPassant {
            for i in friendly_pieces_indexes {
                if (self.bitboards[i] & to_mask) != 0 {
                    self.bitboards[i] ^= move_mask;
                }
            }
            if self.side_to_move == White {
                self.bitboards[p] ^= to_mask >> 8;
            } else {
                self.bitboards[P] ^= to_mask << 8;
            }
        } else if mov.flag == Flag::CastleKingside {
            if self.side_to_move == White {
                let white_kingside_castle_mask: u64 = 0xA0;
                self.bitboards[K] ^= move_mask;
                self.bitboards[R] ^= white_kingside_castle_mask;
            } else {
                let black_kingside_castle_mask: u64 = 0xA000_0000_0000_0000;
                self.bitboards[k] ^= move_mask;
                self.bitboards[r] ^= black_kingside_castle_mask;
            }
        } else if mov.flag == Flag::CastleQueenside {
            if self.side_to_move == White {
                let white_queenside_castle_mask: u64 = 0x09;
                self.bitboards[K] ^= move_mask;
                self.bitboards[R] ^= white_queenside_castle_mask;
            } else {
                let black_queenside_castle_mask: u64 = 0x0900_0000_0000_0000;
                self.bitboards[k] ^= move_mask;
                self.bitboards[r] ^= black_queenside_castle_mask;
            }
        } else if mov.flag == Flag::PromoteBishop
            || mov.flag == Flag::PromoteKnight
            || mov.flag == Flag::PromoteRook
            || mov.flag == Flag::PromoteQueen
            || mov.flag == Flag::PromoteBishopCapture
            || mov.flag == Flag::PromoteKnightCapture
            || mov.flag == Flag::PromoteRookCapture
            || mov.flag == Flag::PromoteQueenCapture
        {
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
            if mov.flag == Flag::PromoteBishopCapture
                || mov.flag == Flag::PromoteKnightCapture
                || mov.flag == Flag::PromoteRookCapture
                || mov.flag == Flag::PromoteQueenCapture
            {
                let captured = undo.captured_piece;
                self.bitboards[captured.unwrap()] ^= to_mask;
            }
        }

        self.phase = undo.phase;
    }
}
