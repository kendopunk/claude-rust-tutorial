//! # Answer 1.13: Labeled loops
//!
//! ## Why
//!
//! `continue 'candidates` abandons the inner loop and advances the outer one. Without the label
//! it would only advance the inner loop, and you'd need a flag.

fn primes(max: u32) -> Vec<u32> {
    let mut found = vec![];
    'candidates: for n in 2..=max {
        for d in 2..n {
            if d * d > n {
                break;
            }
            if n % d == 0 {
                continue 'candidates;
            }
        }
        found.push(n);
    }
    found
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_primes() {
        assert_eq!(primes(20), [2, 3, 5, 7, 11, 13, 17, 19]);
        assert_eq!(primes(2), [2]);
        assert!(primes(1).is_empty());
    }
}
