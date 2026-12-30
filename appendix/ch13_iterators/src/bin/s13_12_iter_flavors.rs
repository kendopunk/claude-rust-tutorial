//! # Answer 13.12: iter, iter_mut and into_iter
//!
//! ## Why
//!
//! `iter()` lends (`&T`), `iter_mut()` lends mutably and `into_iter()` on an owned `Vec` gives
//! the items away. `copied()` signals that it's cheap, while `cloned()` hints at a possible
//! allocation.

fn evens(values: &[i32]) -> Vec<i32> {
    values.iter().copied().filter(|v| v % 2 == 0).collect()
}

fn trim_all(lines: &mut [String]) {
    lines.iter_mut().for_each(|l| *l = l.trim().to_string());
}

/// No cloning, please.
fn non_empty(lines: Vec<String>) -> Vec<String> {
    lines.into_iter().filter(|l| !l.is_empty()).collect()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_three() {
        assert_eq!(evens(&[1, 2, 4]), [2, 4]);
        let mut lines = vec![" a ".to_string(), "  ".to_string()];
        trim_all(&mut lines);
        assert_eq!(lines, ["a", ""]);
        assert_eq!(non_empty(lines), ["a"]);
    }
}
