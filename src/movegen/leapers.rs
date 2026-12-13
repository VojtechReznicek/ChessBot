//! Move generation for knights and kings.
//!
//! Uses precomputed attack masks to determine possible
//! destination squares and separates quiet moves from captures.
//! Also handles castling generation in normal mode.

use super::movespreloader::{KING_ATTACKS, KNIGHT_ATTACKS};
use super::{Flag, Move, MoveGenMode};
use crate::board::{GameState, K, N, SideToMove, k, n};
use crate::movegen::MoveGenMode::Normal;

pub(super) fn generate_knight_moves(
    board: &GameState,
    white_pieces: u64,
    black_pieces: u64,
    knight_moves: &mut Vec<Move>,
    mode: MoveGenMode,
) {
    let (mut knights, friendly_pieces, enemy_pieces) = if board.side_to_move == SideToMove::White {
        (board.bitboards[N], white_pieces, black_pieces)
    } else {
        (board.bitboards[n], black_pieces, white_pieces)
    };

    while knights != 0 {
        let knight_square = knights.trailing_zeros() as u8;
        let mut legal_moves_mask = KNIGHT_ATTACKS[knight_square as usize] & !friendly_pieces;
        let mut legal_captures_mask = legal_moves_mask & enemy_pieces;
        legal_moves_mask &= !enemy_pieces;

        if mode == MoveGenMode::Normal {
            while legal_moves_mask != 0 {
                // Without capture
                let to_index = legal_moves_mask.trailing_zeros() as u8;
                knight_moves.push(Move {
                    from: knight_square,
                    to: to_index,
                    flag: Flag::Normal,
                });
                legal_moves_mask &= legal_moves_mask - 1;
            }
        }

        while legal_captures_mask != 0 {
            let to_index = legal_captures_mask.trailing_zeros() as u8;
            knight_moves.push(Move {
                from: knight_square,
                to: to_index,
                flag: Flag::Capture,
            });
            legal_captures_mask &= legal_captures_mask - 1;
        }

        knights &= knights - 1;
    }
}

pub(super) fn generate_king_moves(
    board: &GameState,
    white_pieces: u64,
    black_pieces: u64,
    occupancy: u64,
    king_moves: &mut Vec<Move>,
    mode: MoveGenMode,
) {
    let (mut kings, friendly_pieces, enemy_pieces) = if board.side_to_move == SideToMove::White {
        (board.bitboards[K], white_pieces, black_pieces)
    } else {
        (board.bitboards[k], black_pieces, white_pieces)
    };

    while kings != 0 {
        let king_square = kings.trailing_zeros() as u8;
        let mut legal_moves_mask = KING_ATTACKS[king_square as usize] & !friendly_pieces; // This ignores getting the king into a check
        let mut legal_captures_mask = legal_moves_mask & enemy_pieces;
        legal_moves_mask &= !enemy_pieces;

        if mode == MoveGenMode::Normal {
            while legal_moves_mask != 0 {
                let to_index = legal_moves_mask.trailing_zeros() as u8;
                king_moves.push(Move {
                    // Normal king move
                    from: king_square,
                    to: to_index,
                    flag: Flag::Normal,
                });
                legal_moves_mask &= legal_moves_mask - 1;
            }
        }
        while legal_captures_mask != 0 {
            let to_index = legal_captures_mask.trailing_zeros() as u8;
            king_moves.push(Move {
                from: king_square,
                to: to_index,
                flag: Flag::Capture,
            });
            legal_captures_mask &= legal_captures_mask - 1;
        }
        if mode == Normal {
            check_for_castle(board, king_square, occupancy, king_moves);
        }

        kings &= kings - 1;
    }
}

fn check_for_castle(board: &GameState, king_square: u8, occupancy: u64, result: &mut Vec<Move>) {
    if king_square == 4 {
        // Castle

        if !board.is_attacked(king_square, false) {
            if board.castling_rights.white_kingside && !board.is_attacked(5, false) {
                if (occupancy & ((1u64 << 5) | (1u64 << 6))) == 0 {
                    // White kingside castle move
                    result.push(Move {
                        from: 4,
                        to: 6,
                        flag: Flag::CastleKingside,
                    })
                }
            }
            if board.castling_rights.white_queenside && !board.is_attacked(3, false) {
                if (occupancy & ((1u64 << 1) | (1u64 << 2) | (1u64 << 3))) == 0 {
                    // White queenside castle move
                    result.push(Move {
                        from: 4,
                        to: 2,
                        flag: Flag::CastleQueenside,
                    })
                }
            }
        }
    } else if king_square == 60 {
        // Castle
        if !board.is_attacked(king_square, true) {
            if board.castling_rights.black_kingside && !board.is_attacked(61, true) {
                if (occupancy & ((1u64 << 61) | (1u64 << 62))) == 0 {
                    // Black kingside castle move
                    result.push(Move {
                        from: 60,
                        to: 62,
                        flag: Flag::CastleKingside,
                    })
                }
            }
            if board.castling_rights.black_queenside && !board.is_attacked(59, true) {
                if (occupancy & ((1u64 << 57) | (1u64 << 58) | (1u64 << 59))) == 0 {
                    // Black queenside castle move
                    result.push(Move {
                        from: 60,
                        to: 58,
                        flag: Flag::CastleQueenside,
                    });
                }
            }
        }
    }
}
