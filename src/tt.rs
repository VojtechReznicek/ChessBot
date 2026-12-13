//! Transposition table for caching previously searched positions.
//!
//! Entries store a Zobrist hash, search depth, score, node type,
//! best move and search generation.
//!
//! The table uses power-of-two indexing and a replacement policy
//! based on entry depth, age and hash equality.
//!
//! # References
//! - <https://chessprogramming.org/Transposition_Table>

use crate::movegen::Move;

#[repr(u8)]
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum NodeType {
    Exact,
    LowerBound,
    UpperBound,
}

#[derive(Clone, Copy)]
pub struct TTEntry {
    pub hash: u64,
    pub score: i32,
    pub depth: u8,
    pub flag: NodeType,
    pub best_move: Option<Move>,
    pub age: u8,
}

impl TTEntry {
    pub const fn empty() -> Self {
        Self {
            hash: 0,
            score: 0,
            depth: 0,
            flag: NodeType::Exact,
            best_move: None,
            age: 0,
        }
    }
}

pub struct TranspositionTable {
    entries: Vec<TTEntry>,
    mask: usize,
    age: u8,
}

impl TranspositionTable {
    pub fn with_size_mb(size_mb: usize) -> Self {
        let bytes = size_mb * 1024 * 1024;
        let raw_len = bytes / core::mem::size_of::<TTEntry>();
        let len = 1usize << (usize::BITS - 1 - raw_len.leading_zeros());
        let entries = vec![TTEntry::empty(); len];
        Self {
            entries,
            mask: len - 1,
            age: 0,
        }
    }

    pub fn new_search(&mut self) {
        self.age = self.age.wrapping_add(1);
    }

    pub fn probe(&self, hash: u64) -> Option<TTEntry> {
        let index = hash as usize & self.mask;
        if self.entries[index].depth != 0 && self.entries[index].hash == hash {
            // depth == 0 would mean that this is a free space to save something to the table
            Some(self.entries[index])
        } else {
            None
        }
    }

    pub fn store(
        &mut self,
        hash: u64,
        depth: u8,
        score: i32,
        flag: NodeType,
        best_move: Option<Move>,
    ) {
        let index = hash as usize & self.mask;
        let e = &self.entries[index];
        if e.depth == 0 || e.hash == hash || depth >= e.depth || e.age != self.age {
            self.entries[index] = TTEntry {
                hash,
                score,
                depth,
                flag,
                best_move,
                age: self.age,
            };
        }
    }

    pub fn clear(&mut self) {
        self.entries.fill(TTEntry::empty());
    }
}
