//! # 8.11: Matching on two things at once
//!
//! **Implement: replace each `todo!()`**
//!
//! Implement a turnstile. `Coin` unlocks it when locked and adds 1 to `refunds` when already
//! unlocked. `Push` locks it when unlocked, and does nothing when locked. `Break` always leads
//! to `Broken`, and a broken turnstile ignores everything.
//!
//! ## Hints
//!
//! 1. Match on the tuple `(state, event)`.
//! 2. Which arm order lets you handle "broken ignores everything" just once?
//!
//! Check: `cargo ex 8 11`   Run `main`: `cargo ex run 8 11`

#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    Locked,
    Unlocked,
    Broken,
}

#[derive(Debug, Clone, Copy)]
enum Event {
    Coin,
    Push,
    Break,
}

fn step(state: State, event: Event, refunds: &mut u32) -> State {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(events: &[Event]) -> (State, u32) {
        let mut refunds = 0;
        let end = events
            .iter()
            .fold(State::Locked, |s, &e| step(s, e, &mut refunds));
        (end, refunds)
    }
    #[test]
    fn transitions() {
        use Event::*;
        assert_eq!(run(&[Push]), (State::Locked, 0));
        assert_eq!(run(&[Coin, Coin, Coin]), (State::Unlocked, 2));
        assert_eq!(run(&[Coin, Push]), (State::Locked, 0));
        assert_eq!(run(&[Break, Coin, Coin, Push]), (State::Broken, 0));
    }
}
