//! Game tree search and best move selection.
//!
//! Combines negamax, alpha-beta pruning, iterative deepening,
//! quiescence search, move ordering and a transposition table.
//!
//! Also provides search cancellation, time management and
//! terminal position detection.
//!
//! The root search is exposed through root_negamax.

mod negamax;
mod ordering;
mod quiescence;
mod time;
mod utils;

mod history;
mod killers;
#[cfg(test)]
mod tests;
mod info;

pub(crate) use self::negamax::root_negamax;
pub(crate) use info::SearchInfo;
