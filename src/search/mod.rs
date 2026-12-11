//! Implements chess position search.

mod negamax;
mod ordering;
mod quiescence;
mod time;
mod utils;

#[cfg(test)]
mod tests;

pub(crate) use self::negamax::root_negamax;
