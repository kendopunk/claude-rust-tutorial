//! # Answer 3.15: A const is not a place
//!
//! ## Why
//!
//! A `const` is effectively pasted in at every use, so each `COUNTER_CONST.fetch_add` acts on a
//! brand new temporary and the final read sees another fresh 0. The `static` is one place, so
//! it reaches 3. Clippy flags interior mutability in a `const` for this reason.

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

const WITH_CONST: u32 = 0;
const WITH_STATIC: u32 = 3;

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
