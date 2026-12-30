//! # 5.12: Changing what you're looping over
//!
//! **Fix it: this file does not compile yet**
//!
//! Remove expired sessions (`ttl == 0`) and decrement the rest. Express it without removing by
//! index inside a loop.
//!
//! ## Hints
//!
//! 1. Iterator invalidation is a compile error in Rust, so look for a `Vec` method that filters
//!    in place.
//! 2. Mind the order: a session with `ttl == 1` survives this round.
//!
//! Check: `cargo ex 5 12`   Run `main`: `cargo ex run 5 12`

#[derive(Debug, PartialEq)]
struct Session {
    id: u32,
    ttl: u32,
}

fn tick(sessions: &mut Vec<Session>) {
    for (i, s) in sessions.iter_mut().enumerate() {
        if s.ttl == 0 {
            sessions.remove(i);
        } else {
            s.ttl -= 1;
        }
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks() {
        let mut v = [(1, 0), (2, 0), (3, 1), (4, 5)]
            .map(|(id, ttl)| Session { id, ttl })
            .into_iter()
            .collect::<Vec<_>>();
        tick(&mut v);
        assert_eq!(v, [Session { id: 3, ttl: 0 }, Session { id: 4, ttl: 4 }]);
    }
}
