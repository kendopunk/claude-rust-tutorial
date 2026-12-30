//! # Answer 4.10: Changing an enum through &mut
//!
//! ## Why
//!
//! `mem::replace` takes the real state out and leaves a placeholder, giving us ownership to
//! match by value. If the code between panicked, the placeholder would remain, so choose a
//! harmless one. Deriving `Default` and using `mem::take` is a neat alternative.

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
        let old = mem::replace(&mut self.state, State::Closed(String::new()));
        self.state = match old {
            State::Idle { host } => State::Active { host, bytes: 0 },
            State::Active { host, bytes } => State::Closed(format!("{host}: {bytes} bytes")),
            closed @ State::Closed(_) => closed,
        };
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
