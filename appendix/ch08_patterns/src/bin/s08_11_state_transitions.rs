//! # Answer 8.11: Matching on two things at once
//!
//! ## Why
//!
//! Matching a tuple turns the code into a transition table. The order matters: `(Broken, _)`
//! comes before `(_, Break)`, though here both lead to the same state.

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
    match (state, event) {
        (State::Broken, _) | (_, Event::Break) => State::Broken,
        (State::Locked, Event::Coin) => State::Unlocked,
        (State::Unlocked, Event::Coin) => {
            *refunds += 1;
            State::Unlocked
        }
        (State::Unlocked | State::Locked, Event::Push) => State::Locked,
    }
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
