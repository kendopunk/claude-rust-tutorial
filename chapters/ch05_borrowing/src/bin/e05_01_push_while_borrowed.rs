//! # 5.1: Shared XOR mutable
//!
//! **Fix it: this file does not compile yet**
//!
//! Fix `push_max` by changing what it holds on to. Don't clone the vector.
//!
//! ## Hints
//!
//! 1. Why might `max` be left dangling after a `push`?
//! 2. `i32` is `Copy`, so you don't have to keep a *reference* to the maximum.
//!
//! Check: `cargo ex 5 1`   Run `main`: `cargo ex run 5 1`

/// Appends the current maximum to the end, and returns it.
fn push_max(v: &mut Vec<i32>) -> Option<i32> {
    let max = v.iter().max()?;
    v.push(*max);
    Some(*max)
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pushes() {
        let mut v = vec![3, 8, 1];
        assert_eq!(push_max(&mut v), Some(8));
        assert_eq!(v, [3, 8, 1, 8]);
        assert_eq!(push_max(&mut vec![]), None);
    }
}
