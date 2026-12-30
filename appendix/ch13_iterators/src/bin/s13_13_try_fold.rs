//! # Answer 13.13: Folding with an early exit
//!
//! ## Why
//!
//! `try_fold` works with any type that supports `?`. A method such as `u64::checked_mul` fits
//! as the closure when the signature matches.

fn checked_product(values: &[u64]) -> Option<u64> {
    values.iter().try_fold(1u64, |acc, &v| acc.checked_mul(v))
}

/// Returns what's left of the budget.
fn spend(budget: u32, costs: &[u32]) -> Result<u32, usize> {
    costs
        .iter()
        .enumerate()
        .try_fold(budget, |left, (i, &cost)| left.checked_sub(cost).ok_or(i))
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn products() {
        assert_eq!(checked_product(&[2, 3, 7]), Some(42));
        assert_eq!(checked_product(&[]), Some(1));
        assert_eq!(checked_product(&[u64::MAX, 2]), None);
    }
    #[test]
    fn spends() {
        assert_eq!(spend(10, &[3, 7]), Ok(0));
        assert_eq!(spend(10, &[3, 8, 1]), Err(1));
    }
}
