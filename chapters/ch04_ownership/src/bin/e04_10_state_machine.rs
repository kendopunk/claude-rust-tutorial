//! # 4.10: Changing an enum through &mut
//!
//! **Implement: replace each `todo!()`**
//!
//! Advance a connection: `Idle` becomes `Active` with the same host and 0 bytes; `Active`
//! becomes `Closed` with the summary `"host: N bytes"`; `Closed` stays as it is. Move the
//! `String`s; don't clone them.
//!
//! ## Hints
//!
//! 1. To match by value you need to own the state, but you only have `&mut self`.
//! 2. Temporarily put a cheap placeholder state in its place.
//!
//! Check: `cargo ex 4 10`   Run `main`: `cargo ex run 4 10`

use std::mem;

#[derive(Debug, PartialEq)]
enum State {
    Idle { host: String },
    Active { host: String, bytes: u64 },
    Closed(String),
}

struct Connection {
    state: State,
}

impl Connection {
    fn advance(&mut self) {
        todo!()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advances() {
        let host = String::from("example.org");
        let ptr = host.as_ptr();
        let mut c = Connection {
            state: State::Idle { host },
        };
        c.advance();
        let State::Active { host, bytes } = &mut c.state else {
            panic!("{:?}", c.state)
        };
        assert_eq!(host.as_ptr(), ptr, "the host should be moved, not cloned");
        *bytes = 42;
        c.advance();
        assert_eq!(c.state, State::Closed("example.org: 42 bytes".into()));
        c.advance();
        assert_eq!(c.state, State::Closed("example.org: 42 bytes".into()));
    }
}
