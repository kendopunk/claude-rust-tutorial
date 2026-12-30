//! # Answer 6.8: Merging sorted slices
//!
//! ## Why
//!
//! Matching `(a, b)` handles "one is empty" and "both have a head" in one place. `<=` keeps the
//! merge stable, taking from `a` on ties. Re-slicing is free, as it only adjusts a pointer and
//! a length.

fn merge(mut a: &[i32], mut b: &[i32]) -> Vec<i32> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    loop {
        match (a, b) {
            ([x, rest @ ..], [y, ..]) if x <= y => {
                out.push(*x);
                a = rest;
            }
            ([_, ..], [y, rest @ ..]) => {
                out.push(*y);
                b = rest;
            }
            (tail, []) | ([], tail) => {
                out.extend_from_slice(tail);
                return out;
            }
        }
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges() {
        assert_eq!(merge(&[1, 4, 6], &[2, 3, 5, 9]), [1, 2, 3, 4, 5, 6, 9]);
        assert_eq!(merge(&[], &[1]), [1]);
        assert_eq!(merge(&[1, 1], &[1]), [1, 1, 1]);
        assert!(merge(&[], &[]).is_empty());
    }
}
