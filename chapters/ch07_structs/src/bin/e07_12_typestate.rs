//! # 7.12: States in the type system
//!
//! **Fix it: this file does not compile yet**
//!
//! `send` must be callable only on a signed document, and that check should happen at compile
//! time. At the moment `sign` returns the wrong type. Fix `sign` and place `send` in the right
//! `impl`.
//!
//! ## Hints
//!
//! 1. `Document<Draft>` and `Document<Signed>` are different types and can have different
//!    methods.
//! 2. `PhantomData` is a zero-sized value; make a new one for the new state.
//!
//! Check: `cargo ex 7 12`   Run `main`: `cargo ex run 7 12`

use std::marker::PhantomData;

struct Draft;
struct Signed;

struct Document<State> {
    text: String,
    state: PhantomData<State>,
}

impl Document<Draft> {
    fn new(text: &str) -> Self {
        Document {
            text: text.to_string(),
            state: PhantomData,
        }
    }

    fn sign(self, by: &str) -> Self {
        Document {
            text: format!("{} -- {by}", self.text),
            state: self.state,
        }
    }

    fn send(self) -> String {
        format!("sent: {}", self.text)
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_documents_can_be_sent() {
        let signed: Document<Signed> = Document::new("contract").sign("Ann");
        assert_eq!(signed.send(), "sent: contract -- Ann");
    }
    #[test]
    fn state_is_free() {
        assert_eq!(size_of::<Document<Draft>>(), size_of::<String>());
    }
}
