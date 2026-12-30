//! # 11.7: One lifetime too few
//!
//! **Fix it: this file does not compile yet**
//!
//! `Parser` borrows its text, and `rest` returns part of it. The signature ties the result to
//! the parser rather than the text, so `tail` won't compile. Fix the signature of `rest`.
//!
//! ## Hints
//!
//! 1. Write out the elided lifetimes of `rest`. Which one does the output get?
//! 2. What should the returned slice be allowed to outlive?
//!
//! Check: `cargo ex 11 7`   Run `main`: `cargo ex run 11 7`

struct Parser<'t> {
    text: &'t str,
    pos: usize,
}

impl<'t> Parser<'t> {
    fn skip(&mut self, n: usize) -> &mut Self {
        self.pos = (self.pos + n).min(self.text.len());
        self
    }

    fn rest(&self) -> &str {
        &self.text[self.pos..]
    }
}

fn tail(text: &str, n: usize) -> &str {
    let mut parser = Parser { text, pos: 0 };
    parser.skip(n);
    parser.rest()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tails() {
        assert_eq!(tail("abcdef", 4), "ef");
        assert_eq!(tail("ab", 4), "");
    }
}
