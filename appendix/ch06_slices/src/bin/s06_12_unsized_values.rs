//! # Answer 6.12: Slices must live behind a pointer
//!
//! ## Why
//!
//! `[T]` and `str` are dynamically sized: they can't be stored in a variable, passed or
//! returned by value. You always handle them through a pointer such as `&[T]`, `&mut [T]` or
//! `Box<[T]>`, which also carries the length.

fn middle(v: &[i32]) -> &[i32] {
    let inner: &[i32] = &v[1..v.len() - 1];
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
