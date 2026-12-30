//! # 4.5: Ownership in, ownership out
//!
//! **Implement: replace each `todo!()`**
//!
//! Append `", "` and `item` to `list` (no separator if `list` is empty) and return it. Because
//! you own `list`, you can reuse its buffer instead of allocating a new string.
//!
//! ## Hints
//!
//! 1. A parameter can be declared `mut` when you own it.
//! 2. The test checks that the buffer's address doesn't change when there's enough capacity.
//!
//! Check: `cargo ex 4 5`   Run `main`: `cargo ex run 4 5`

fn append(mut list: String, item: &str) -> String {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appends() {
        assert_eq!(append(String::new(), "a"), "a");
        assert_eq!(append("a".into(), "b"), "a, b");
    }
    #[test]
    fn reuses_the_buffer() {
        let mut s = String::with_capacity(64);
        s.push('a');
        let before = s.as_ptr();
        let joined = append(s, "b");
        assert_eq!(joined.as_ptr(), before);
    }
}
