//! Pawn move generation using bitboard operations.
//!
//! Generates single pushes, double pushes, captures, promotions
//! and en passant.
//!
//! Tactical mode masks quiet pawn pushes to retain only moves
//! resulting in immediate promotion.
//!
//! # References
//! - <https://chessprogramming.org/Bitboards>

use super::{FILE_A, FILE_H, Flag, Move, MoveGenMode, RANK_2, RANK_7};
use crate::board::{GameState, P, SideToMove, p};
use crate::movegen::MoveGenMode::Normal;

pub(super) fn generate_pawn_moves(
    board: &GameState,
    white_pieces: u64,
    black_pieces: u64,
    occupancy: u64,
    pawn_moves: &mut Vec<Move>,
    mode: MoveGenMode,
) {
    if board.side_to_move == SideToMove::White {
        let white_pawns = board.bitboards[P];
        let mut basic_moves_mask = (white_pawns << 8) & !occupancy;
        if mode == MoveGenMode::Tactical {
            basic_moves_mask &= 0xFF00000000000000;
        }
        let mut twostep_mask = (((white_pawns & RANK_2) << 8) & !occupancy) << 8 & !occupancy;
        while basic_moves_mask != 0 {
            let to_index = basic_moves_mask.trailing_zeros() as u8;
            if to_index > 55 {
                // Promoting
                pawn_moves.push(Move {
                    from: to_index - 8,
                    to: to_index,
                    flag: Flag::PromoteQueen,
                });
                pawn_moves.push(Move {
                    from: to_index - 8,
                    to: to_index,
                    flag: Flag::PromoteRook,
                });
                pawn_moves.push(Move {
                    from: to_index - 8,
                    to: to_index,
                    flag: Flag::PromoteBishop,
                });
                pawn_moves.push(Move {
                    from: to_index - 8,
                    to: to_index,
                    flag: Flag::PromoteKnight,
                });
            } else {
                pawn_moves.push(Move {
                    from: to_index - 8,
                    to: to_index,
                    flag: Flag::Normal,
                });
            }

            basic_moves_mask &= basic_moves_mask - 1;
        }
        if mode == Normal {
            while twostep_mask != 0 {
                let to_index = twostep_mask.trailing_zeros() as u8;
                pawn_moves.push(Move {
                    from: to_index - 16,
                    to: to_index,
                    flag: Flag::DoublePush,
                });
                twostep_mask &= twostep_mask - 1;
            }
        }

        let mut left_attacks_mask = ((white_pawns & !FILE_A) << 7) & black_pieces;
        let mut right_attacks_mask = ((white_pawns & !FILE_H) << 9) & black_pieces;
        while left_attacks_mask != 0 {
            // Capture
            let to_index = left_attacks_mask.trailing_zeros() as u8;
            if to_index > 55 {
                // Promoting
                pawn_moves.push(Move {
                    from: to_index - 7,
                    to: to_index,
                    flag: Flag::PromoteQueenCapture,
                });
                pawn_moves.push(Move {
                    from: to_index - 7,
                    to: to_index,
                    flag: Flag::PromoteRookCapture,
                });
                pawn_moves.push(Move {
                    from: to_index - 7,
                    to: to_index,
                    flag: Flag::PromoteBishopCapture,
                });
                pawn_moves.push(Move {
                    from: to_index - 7,
                    to: to_index,
                    flag: Flag::PromoteKnightCapture,
                });
            } else {
                pawn_moves.push(Move {
                    from: to_index - 7,
                    to: to_index,
                    flag: Flag::Capture,
                });
            }

            left_attacks_mask &= left_attacks_mask - 1;
        }
        while right_attacks_mask != 0 {
            // Capture
            let to_index = right_attacks_mask.trailing_zeros() as u8;
            if to_index > 55 {
                // Promoting
                pawn_moves.push(Move {
                    from: to_index - 9,
                    to: to_index,
                    flag: Flag::PromoteQueenCapture,
                });
                pawn_moves.push(Move {
                    from: to_index - 9,
                    to: to_index,
                    flag: Flag::PromoteRookCapture,
                });
                pawn_moves.push(Move {
                    from: to_index - 9,
                    to: to_index,
                    flag: Flag::PromoteBishopCapture,
                });
                pawn_moves.push(Move {
                    from: to_index - 9,
                    to: to_index,
                    flag: Flag::PromoteKnightCapture,
                });
            } else {
                pawn_moves.push(Move {
                    from: to_index - 9,
                    to: to_index,
                    flag: Flag::Capture,
                });
            }
            right_attacks_mask &= right_attacks_mask - 1;
        }

        if board.en_passant_mask >> 7 & (white_pawns & !FILE_A) != 0 {
            let to_index = board.en_passant_mask.trailing_zeros() as u8;
            pawn_moves.push(Move {
                from: to_index - 7,
                to: to_index,
                flag: Flag::EnPassant,
            })
        }
        if board.en_passant_mask >> 9 & (white_pawns & !FILE_H) != 0 {
            let to_index = board.en_passant_mask.trailing_zeros() as u8;
            pawn_moves.push(Move {
                from: to_index - 9,
                to: to_index,
                flag: Flag::EnPassant,
            })
        }
    } else {
        // Black
        let black_pawns = board.bitboards[p];
        let mut basic_moves_mask = (black_pawns >> 8) & !occupancy;

        if mode == MoveGenMode::Tactical {
            basic_moves_mask &= 0x00000000000000FF;
        }

        let mut twostep_mask = (((black_pawns & RANK_7) >> 8) & !occupancy) >> 8 & !occupancy;

        while basic_moves_mask != 0 {
            let to_index = basic_moves_mask.trailing_zeros() as u8;
            if to_index < 8 {
                // Promoting
                pawn_moves.push(Move {
                    from: to_index + 8,
                    to: to_index,
                    flag: Flag::PromoteQueen,
                });
                pawn_moves.push(Move {
                    from: to_index + 8,
                    to: to_index,
                    flag: Flag::PromoteRook,
                });
                pawn_moves.push(Move {
                    from: to_index + 8,
                    to: to_index,
                    flag: Flag::PromoteBishop,
                });
                pawn_moves.push(Move {
                    from: to_index + 8,
                    to: to_index,
                    flag: Flag::PromoteKnight,
                });
            } else {
                pawn_moves.push(Move {
                    from: to_index + 8,
                    to: to_index,
                    flag: Flag::Normal,
                });
            }
            basic_moves_mask &= basic_moves_mask - 1;
        }

        if mode == Normal {
            while twostep_mask != 0 {
                let to_index = twostep_mask.trailing_zeros() as u8;
                pawn_moves.push(Move {
                    from: to_index + 16,
                    to: to_index,
                    flag: Flag::DoublePush,
                });
                twostep_mask &= twostep_mask - 1;
            }
        }

        let mut left_attacks_mask = ((black_pawns & !FILE_H) >> 7) & white_pieces;
        let mut right_attacks_mask = ((black_pawns & !FILE_A) >> 9) & white_pieces;

        while left_attacks_mask != 0 {
            // Capture
            let to_index = left_attacks_mask.trailing_zeros() as u8;
            if to_index < 8 {
                // Promoting
                pawn_moves.push(Move {
                    from: to_index + 7,
                    to: to_index,
                    flag: Flag::PromoteQueenCapture,
                });
                pawn_moves.push(Move {
                    from: to_index + 7,
                    to: to_index,
                    flag: Flag::PromoteRookCapture,
                });
                pawn_moves.push(Move {
                    from: to_index + 7,
                    to: to_index,
                    flag: Flag::PromoteBishopCapture,
                });
                pawn_moves.push(Move {
                    from: to_index + 7,
                    to: to_index,
                    flag: Flag::PromoteKnightCapture,
                });
            } else {
                pawn_moves.push(Move {
                    from: to_index + 7,
                    to: to_index,
                    flag: Flag::Capture,
                });
            }
            left_attacks_mask &= left_attacks_mask - 1;
        }

        while right_attacks_mask != 0 {
            // Capture
            let to_index = right_attacks_mask.trailing_zeros() as u8;
            if to_index < 8 {
                // Promoting
                pawn_moves.push(Move {
                    from: to_index + 9,
                    to: to_index,
                    flag: Flag::PromoteQueenCapture,
                });
                pawn_moves.push(Move {
                    from: to_index + 9,
                    to: to_index,
                    flag: Flag::PromoteRookCapture,
                });
                pawn_moves.push(Move {
                    from: to_index + 9,
                    to: to_index,
                    flag: Flag::PromoteBishopCapture,
                });
                pawn_moves.push(Move {
                    from: to_index + 9,
                    to: to_index,
                    flag: Flag::PromoteKnightCapture,
                });
            } else {
                pawn_moves.push(Move {
                    from: to_index + 9,
                    to: to_index,
                    flag: Flag::Capture,
                });
            }
            right_attacks_mask &= right_attacks_mask - 1;
        }
        if board.en_passant_mask << 7 & (black_pawns & !FILE_H) != 0 {
            let to_index = board.en_passant_mask.trailing_zeros() as u8;
            pawn_moves.push(Move {
                from: to_index + 7,
                to: to_index,
                flag: Flag::EnPassant,
            })
        }
        if board.en_passant_mask << 9 & (black_pawns & !FILE_A) != 0 {
            let to_index = board.en_passant_mask.trailing_zeros() as u8;
            pawn_moves.push(Move {
                from: to_index + 9,
                to: to_index,
                flag: Flag::EnPassant,
            })
        }
    }
}
