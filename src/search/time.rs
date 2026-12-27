//! Shared search timing and cancellation state.
//!
//! Tracks the search time limit, elapsed time, node count
//! and an atomic stop signal received from the UCI thread.
//!
//! # References
//! - <https://chessprogramming.org/Time_Management>

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub(super) struct TimeManagement {
    pub limit: Duration,
    pub start: Instant,
    pub nodes_passed: u64,
    pub stopped: bool,
    pub stop_signal: Arc<AtomicBool>,
    pub seldepth: usize,
}
