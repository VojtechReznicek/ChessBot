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
}
