use crate::board::GameState;

use super::evaluate;
#[test]
fn test_startpos() {
    assert_eq!(evaluate(&GameState::new()), 0);
}
