//! # 3.15: A const is not a place
//!
//! **Predict: fill in the answers *before* running anything**
//!
//! `COUNTER_CONST` and `COUNTER_STATIC` have the same type and initial value. Each function
//! increments its counter three times and then reads it. Predict the results.
//!
//! ## Hints
//!
//! 1. A `static` is a single memory location. A `const` is a value that is... used how,
//!    exactly?
//!
//! Check: `cargo ex 3 15`   Run `main`: `cargo ex run 3 15`

use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

const COUNTER_CONST: AtomicU32 = AtomicU32::new(0);
static COUNTER_STATIC: AtomicU32 = AtomicU32::new(0);

#[allow(const_item_interior_mutations, clippy::borrow_interior_mutable_const)]
fn count_const() -> u32 {
    for _ in 0..3 {
        COUNTER_CONST.fetch_add(1, Relaxed);
    }
    COUNTER_CONST.load(Relaxed)
}

fn count_static() -> u32 {
    for _ in 0..3 {
        COUNTER_STATIC.fetch_add(1, Relaxed);
    }
    COUNTER_STATIC.load(Relaxed)
}

const WITH_CONST: u32 = 99;
const WITH_STATIC: u32 = 99;

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn predictions() {
        assert!(count_const() == WITH_CONST, "count_const()");
        assert!(count_static() == WITH_STATIC, "count_static()");
    }
}
