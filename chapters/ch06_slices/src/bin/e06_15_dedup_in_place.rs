//! # 6.15: The read/write index technique
//!
//! **Implement: replace each `todo!()`**
//!
//! Remove consecutive duplicates by compacting unique values to the front of the slice. Return
//! the part of the slice that holds them. Don't allocate.
//!
//! ## Hints
//!
//! 1. Keep one index for reading and another for the next write position.
//! 2. The return value is a subslice of the parameter.
//!
//! Check: `cargo ex 6 15`   Run `main`: `cargo ex run 6 15`

fn dedup(v: &mut [i32]) -> &mut [i32] {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dedups() {
        assert_eq!(dedup(&mut [1, 1, 2, 3, 3, 3, 1]), [1, 2, 3, 1]);
        assert_eq!(dedup(&mut [7, 7, 7]), [7]);
        assert!(dedup(&mut []).is_empty());
    }
}
