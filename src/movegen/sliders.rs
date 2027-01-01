//! Move generation for sliding pieces: bishops, rooks and queens.
//!
//! Uses precomputed directional attack rays and board occupancy
//! to determine reachable squares.
//! Rays are truncated at the first occupied square.
//!
//! # References
//! - <https://chessprogramming.org/Sliding_Pieces>
//! - <https://chessprogramming.org/Bitboards>

use super::movespreloader::{
    EAST_ATTACKS, NORTH_ATTACKS, NORTH_EAST_ATTACKS, NORTH_WEST_ATTACKS, SOUTH_ATTACKS,
    SOUTH_EAST_ATTACKS, SOUTH_WEST_ATTACKS, WEST_ATTACKS,
};
use super::{Flag, Move, MoveGenMode};
use crate::board::{B, GameState, Q, R, SideToMove, b, q, r};
use crate::movegen::magics::bishop_attacks;
use crate::movegen::MoveGenMode::Normal;

pub(super) fn generate_rook_moves(
    board: &GameState,
    white_pieces: u64,
    black_pieces: u64,
    occupancy: u64,
    rook_moves: &mut Vec<Move>,
    mode: MoveGenMode,
) {
    let (mut rooks, enemy_pieces) = if board.side_to_move == SideToMove::White {
        (board.bitboards[R] | board.bitboards[Q], black_pieces)
    } else {
        (board.bitboards[r] | board.bitboards[q], white_pieces)
    };

    while rooks != 0 {
        let rook_index = rooks.trailing_zeros() as u8;
        let north_obstacle =
            (NORTH_ATTACKS[rook_index as usize] & occupancy).trailing_zeros() as usize;
        let north_ray = if north_obstacle != 64 {
            NORTH_ATTACKS[rook_index as usize] ^ NORTH_ATTACKS[north_obstacle]
        } else {
            NORTH_ATTACKS[rook_index as usize]
        };

        let south_zeros = (SOUTH_ATTACKS[rook_index as usize] & occupancy).leading_zeros() as usize;
        let south_ray = if south_zeros != 64 {
            SOUTH_ATTACKS[rook_index as usize] ^ SOUTH_ATTACKS[63 - south_zeros]
        } else {
            SOUTH_ATTACKS[rook_index as usize]
        };

        let east_obstacle =
            (EAST_ATTACKS[rook_index as usize] & occupancy).trailing_zeros() as usize;
        let east_ray = if east_obstacle != 64 {
            EAST_ATTACKS[rook_index as usize] ^ EAST_ATTACKS[east_obstacle]
        } else {
            EAST_ATTACKS[rook_index as usize]
        };

        let west_zeros = (WEST_ATTACKS[rook_index as usize] & occupancy).leading_zeros() as usize;
        let west_ray = if west_zeros != 64 {
            WEST_ATTACKS[rook_index as usize] ^ WEST_ATTACKS[63 - west_zeros]
        } else {
            WEST_ATTACKS[rook_index as usize]
        };

        let all_rays = north_ray | west_ray | south_ray | east_ray;
        rays_to_moves(
            rook_index,
            all_rays,
            occupancy,
            enemy_pieces,
            rook_moves,
            mode,
        );

        rooks &= rooks - 1;
    }
}

pub(super) fn generate_bishop_moves(
    board: &GameState,
    white_pieces: u64,
    black_pieces: u64,
    occupancy: u64,
    bishop_moves: &mut Vec<Move>,
    mode: MoveGenMode,
) {
    let (mut bishops, enemy_pieces) = if board.side_to_move == SideToMove::White {
        (board.bitboards[B] | board.bitboards[Q], black_pieces)
    } else {
        (board.bitboards[b] | board.bitboards[q], white_pieces)
    };

    while bishops != 0 {
        let bishop_index = bishops.trailing_zeros() as usize;

        let all_rays = bishop_attacks(bishop_index, occupancy);


        rays_to_moves(
            bishop_index as u8,
            all_rays,
            occupancy,
            enemy_pieces,
            bishop_moves,
            mode,
        );

        bishops &= bishops - 1;
    }
}

pub(super) fn bishop_attacks_reference(bishop_index: usize, occupancy: u64) -> u64 {
    let northeast_obstacle =
        (NORTH_EAST_ATTACKS[bishop_index] & occupancy).trailing_zeros() as usize;
    let northeast_ray = if northeast_obstacle != 64 {
        NORTH_EAST_ATTACKS[bishop_index] ^ NORTH_EAST_ATTACKS[northeast_obstacle]
    } else {
        NORTH_EAST_ATTACKS[bishop_index]
    };

    let northwest_obstacle =
        (NORTH_WEST_ATTACKS[bishop_index] & occupancy).trailing_zeros() as usize;
    let northwest_ray = if northwest_obstacle != 64 {
        NORTH_WEST_ATTACKS[bishop_index] ^ NORTH_WEST_ATTACKS[northwest_obstacle]
    } else {
        NORTH_WEST_ATTACKS[bishop_index]
    };

    let southeast_obstacle =
        (SOUTH_EAST_ATTACKS[bishop_index] & occupancy).leading_zeros() as usize;
    let southeast_ray = if southeast_obstacle != 64 {
        SOUTH_EAST_ATTACKS[bishop_index] ^ SOUTH_EAST_ATTACKS[63 - southeast_obstacle]
    } else {
        SOUTH_EAST_ATTACKS[bishop_index]
    };

    let southwest_obstacle =
        (SOUTH_WEST_ATTACKS[bishop_index] & occupancy).leading_zeros() as usize;
    let southwest_ray = if southwest_obstacle != 64 {
        SOUTH_WEST_ATTACKS[bishop_index] ^ SOUTH_WEST_ATTACKS[63 - southwest_obstacle]
    } else {
        SOUTH_WEST_ATTACKS[bishop_index]
    };

    let all_rays = northeast_ray | northwest_ray | southeast_ray | southwest_ray;
    all_rays
}



fn rays_to_moves(
    my_index: u8,
    all_rays: u64,
    occupancy: u64,
    enemy_pieces: u64,
    moves: &mut Vec<Move>,
    mode: MoveGenMode,
) {
    let mut normal_rays = all_rays & !occupancy;
    let mut captures = all_rays & enemy_pieces;
    if mode == Normal {
        while normal_rays != 0 {
            moves.push(Move {
                from: my_index,
                to: normal_rays.trailing_zeros() as u8,
                flag: Flag::Normal,
            });
            normal_rays &= normal_rays - 1;
        }
    }

    while captures != 0 {
        moves.push(Move {
            from: my_index,
            to: captures.trailing_zeros() as u8,
            flag: Flag::Capture,
        });
        captures &= captures - 1;
    }
}
