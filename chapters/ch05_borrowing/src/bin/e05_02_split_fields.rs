//! # 5.2: Borrowing two fields at once
//!
//! **Fix it: this file does not compile yet**
//!
//! `log_all` borrows `self.lines` while calling a `&mut self` method. Restructure it so the
//! borrow checker can see that the two fields are separate. Don't clone or collect.
//!
//! ## Hints
//!
//! 1. A method taking `&mut self` borrows *every* field, whatever its body does.
//! 2. Within one function body, the borrow checker does track fields separately.
//!
//! Check: `cargo ex 5 2`   Run `main`: `cargo ex run 5 2`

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
            self.count(line.len());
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
