//! # Answer 5.1: Shared XOR mutable
//!
//! ## Why
//!
//! `push` may reallocate, which would leave `max` pointing at freed memory. Copying the `i32`
//! out ends the shared borrow before the mutable one begins.

/// Appends the current maximum to the end, and returns it.
fn push_max(v: &mut Vec<i32>) -> Option<i32> {
    let max = *v.iter().max()?;
    v.push(max);
    Some(max)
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
