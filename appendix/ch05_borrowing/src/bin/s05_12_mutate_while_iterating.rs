//! # Answer 5.12: Changing what you're looping over
//!
//! ## Why
//!
//! `retain_mut` hands you `&mut T` and keeps the elements for which the closure returns true,
//! in O(n). Removing by index in a loop is O(n^2) and easy to get wrong. Plain `retain`
//! followed by a second loop is fine too.

#[derive(Debug, PartialEq)]
struct Session {
    id: u32,
    ttl: u32,
}

fn tick(sessions: &mut Vec<Session>) {
    sessions.retain_mut(|s| {
        if s.ttl == 0 {
            return false;
        }
        s.ttl -= 1;
        true
    });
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
