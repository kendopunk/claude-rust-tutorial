//! # Answer 2.9: Memory layout
//!
//! ## Why
//!
//! `char` is 4 bytes. `&str` is a fat pointer: address + length = 16. `Option<Box<T>>` uses the
//! null pointer as `None`, so it stays 8. Default-layout structs may be reordered: u32 + u8 +
//! u8 + 2 padding = 8. `repr(C)` keeps declaration order: 1 + 3 pad + 4 + 1 + 3 pad = 12.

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

const CHAR: usize = 4;
const STR_REF: usize = 16;
const OPTION_BOX: usize = 8;
const REORDERABLE: usize = 8;
const IN_ORDER: usize = 12;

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
