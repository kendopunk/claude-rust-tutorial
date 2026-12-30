//! # Answer 7.12: States in the type system
//!
//! ## Why
//!
//! Each state is a distinct type, so `draft.send()` doesn't exist and can't be called. `sign`
//! consumes the draft, and there's no way to keep using the old state. The marker types cost
//! nothing at run time.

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

    fn sign(self, by: &str) -> Document<Signed> {
        Document {
            text: format!("{} -- {by}", self.text),
            state: PhantomData,
        }
    }
}

impl Document<Signed> {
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
