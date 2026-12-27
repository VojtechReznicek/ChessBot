//! Search statistics reported after completed search iterations.

use std::time::Duration;

pub(crate) struct SearchInfo {
    pub depth: i8,
    pub seldepth: usize,
    pub score: i32,
    pub nodes: u64,
    pub elapsed: Duration,
}
