//! # Answer 8.8: Looping while a pattern matches
//!
//! ## Why
//!
//! Pushing the *expected closer* keeps the comparison to `stack.pop() != Some(c)`, covering
//! both a mismatch and an empty stack. `while let Some(x) = stack.pop()` is the usual worklist
//! loop.

fn balanced(text: &str) -> bool {
    let mut stack = vec![];
    for c in text.chars() {
        match c {
            '(' => stack.push(')'),
            '[' => stack.push(']'),
            '{' => stack.push('}'),
            ')' | ']' | '}' if stack.pop() != Some(c) => return false,
            _ => {}
        }
    }
    stack.is_empty()
}

fn drain_until(stack: &mut Vec<i32>, stop: i32) -> Vec<i32> {
    let mut popped = vec![];
    while let Some(value) = stack.pop() {
        if value == stop {
            break;
        }
        popped.push(value);
    }
    popped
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
