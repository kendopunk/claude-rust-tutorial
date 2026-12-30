//! # 13.13: Folding with an early exit
//!
//! **Implement: replace each `todo!()`**
//!
//! `checked_product` returns `None` on overflow. `spend` subtracts costs from a budget, and on
//! failure returns the 0-based index of the first item that isn't affordable.
//!
//! ## Hints
//!
//! 1. `try_fold` stops at the first `None` or `Err`.
//! 2. Combine it with `enumerate` for `spend`.
//!
//! Check: `cargo ex 13 13`   Run `main`: `cargo ex run 13 13`

fn checked_product(values: &[u64]) -> Option<u64> {
    todo!()
}

/// Returns what's left of the budget.
fn spend(budget: u32, costs: &[u32]) -> Result<u32, usize> {
    todo!()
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
