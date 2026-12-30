//! # 2.9: Memory layout
//!
//! **Predict: fill in the answers *before* running anything**
//!
//! Predict the size in bytes of each type on a 64-bit machine.
//!
//! ## Hints
//!
//! 1. Think about alignment padding, and about whether the compiler may reorder fields.
//! 2. A `Box` can never be null. Could `Option` exploit that?
//!
//! Check: `cargo ex 2 9`   Run `main`: `cargo ex run 2 9`

struct Reorderable {
    a: u8,
    b: u32,
    c: u8,
}

#[repr(C)]
struct InOrder {
    a: u8,
    b: u32,
    c: u8,
}

const CHAR: usize = 0;
const STR_REF: usize = 0;
const OPTION_BOX: usize = 0;
const REORDERABLE: usize = 0;
const IN_ORDER: usize = 0;

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn predictions() {
        assert!(size_of::<char>() == CHAR, "char");
        assert!(size_of::<&str>() == STR_REF, "&str");
        assert!(
            size_of::<Option<Box<u64>>>() == OPTION_BOX,
            "Option<Box<u64>>"
        );
        assert!(size_of::<Reorderable>() == REORDERABLE, "Reorderable");
        assert!(size_of::<InOrder>() == IN_ORDER, "InOrder");
    }
}
