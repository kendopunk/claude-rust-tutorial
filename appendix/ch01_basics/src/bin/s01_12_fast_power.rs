//! # Answer 1.12: Recursion
//!
//! ## Why
//!
//! x^(2k) = (x^k)^2, and an odd exponent needs one extra factor. Binding the recursive result
//! means one recursive call per level, so the depth and work are both O(log n).

fn power(base: u64, exp: u32) -> u64 {
    if exp == 0 {
        return 1;
    }
    let half = power(base, exp / 2);
    if exp % 2 == 0 {
        half * half
    } else {
        half * half * base
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small() {
        assert_eq!(power(2, 10), 1024);
        assert_eq!(power(3, 5), 243);
        assert_eq!(power(9, 0), 1);
    }
    #[test]
    fn huge_exponent_is_fast() {
        assert_eq!(power(1, u32::MAX), 1);
    }
}
