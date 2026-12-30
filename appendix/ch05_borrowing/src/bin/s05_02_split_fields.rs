//! # Answer 5.2: Borrowing two fields at once
//!
//! ## Why
//!
//! Borrows of distinct fields are independent inside one body, but a method call borrows all of
//! `self`, because only signatures are considered. Options: inline the access as here, move
//! `count` into its own type with its own method, or write a free function taking just the
//! fields it needs.

struct Logger {
    lines: Vec<String>,
    total_bytes: usize,
}

impl Logger {
    fn count(&mut self, bytes: usize) {
        self.total_bytes += bytes;
    }

    fn log_all(&mut self) {
        for line in &self.lines {
            self.total_bytes += line.len();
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
    fn counts() {
        let mut l = Logger {
            lines: vec!["ab".into(), "cde".into()],
            total_bytes: 1,
        };
        l.log_all();
        assert_eq!(l.total_bytes, 6);
    }
}
