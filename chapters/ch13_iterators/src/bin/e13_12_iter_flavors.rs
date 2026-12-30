//! # 13.12: iter, iter_mut and into_iter
//!
//! **Fix it: this file does not compile yet**
//!
//! The item types don't fit in any of these three functions. Fix the iterator chains, not the
//! signatures.
//!
//! ## Hints
//!
//! 1. What is the item type in each case: `T`, `&T` or `&mut T`?
//! 2. `copied` and `cloned` turn references into values.
//!
//! Check: `cargo ex 13 12`   Run `main`: `cargo ex run 13 12`

fn evens(values: &[i32]) -> Vec<i32> {
    values.iter().filter(|v| *v % 2 == 0).collect()
}

fn trim_all(lines: &mut [String]) {
    lines.iter().for_each(|l| *l = l.trim().to_string());
}

/// No cloning, please.
fn non_empty(lines: Vec<String>) -> Vec<String> {
    lines.iter().filter(|l| !l.is_empty()).collect()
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
