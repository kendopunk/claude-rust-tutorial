//! # Answer 11.7: One lifetime too few
//!
//! ## Why
//!
//! Elision gives the output the lifetime of `&self`. Because the data really lives for `'t`,
//! saying so (`-> &'t str`) lets the slice outlive the temporary parser. It's sound since
//! `self.text` is a `&'t str`, which can be copied out.

struct Parser<'t> {
    text: &'t str,
    pos: usize,
}

impl<'t> Parser<'t> {
    fn skip(&mut self, n: usize) -> &mut Self {
        self.pos = (self.pos + n).min(self.text.len());
        self
    }

    fn rest(&self) -> &'t str {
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
