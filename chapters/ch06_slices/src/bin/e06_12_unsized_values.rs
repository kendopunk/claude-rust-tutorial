//! # 6.12: Slices must live behind a pointer
//!
//! **Fix it: this file does not compile yet**
//!
//! Three type errors, all with the same cause. Fix them without calling `to_vec`.
//!
//! ## Hints
//!
//! 1. How large is a `[i32]`? The compiler needs to know that to put it in a variable.
//!
//! Check: `cargo ex 6 12`   Run `main`: `cargo ex run 6 12`

fn middle(v: [i32]) -> [i32] {
    let inner: [i32] = v[1..v.len() - 1];
    inner
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_ends() {
        assert_eq!(middle(&[1, 2, 3, 4]), [2, 3]);
        assert!(middle(&[1, 2]).is_empty());
    }
}
