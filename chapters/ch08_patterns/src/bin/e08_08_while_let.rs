//! # 8.8: Looping while a pattern matches
//!
//! **Implement: replace each `todo!()`**
//!
//! Check that brackets `()[]{}` are balanced, ignoring other characters. Then implement
//! `drain_until`, which pops from the back of the stack until it has removed `stop` (or emptied
//! the stack), and returns the popped values *without* `stop`.
//!
//! ## Hints
//!
//! 1. What must the top of the stack be when a closing bracket arrives?
//! 2. `while let` can bind the popped value, and the body can still `break`.
//!
//! Check: `cargo ex 8 8`   Run `main`: `cargo ex run 8 8`

fn balanced(text: &str) -> bool {
    todo!()
}

fn drain_until(stack: &mut Vec<i32>, stop: i32) -> Vec<i32> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brackets() {
        assert!(balanced("f(a[1], {b})"));
        assert!(balanced(""));
        for bad in ["(", ")", "(]", "([)]", "())"] {
            assert!(!balanced(bad), "input {bad:?}");
        }
    }
    #[test]
    fn drains() {
        let mut s = vec![1, 2, 3, 4];
        assert_eq!(drain_until(&mut s, 2), [4, 3]);
        assert_eq!(s, [1]);
        assert_eq!(drain_until(&mut s, 9), [1]);
    }
}
