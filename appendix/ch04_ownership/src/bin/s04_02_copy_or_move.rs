//! # Answer 4.2: Which types are Copy?
//!
//! ## Why
//!
//! `&T` is Copy (sharing is fine) but `&mut T` isn't, because two copies would alias. Tuples,
//! arrays and options are Copy when their contents are. Function pointers are Copy. Anything
//! owning heap memory (`String`, `Box`) isn't. `Range<i32>` deliberately isn't either: it is an
//! iterator, and silently copying one leads to confusing bugs.

use std::marker::PhantomData;

const CHAR: Option<bool> = Some(true);
const STRING: Option<bool> = Some(false);
const STR_REF: Option<bool> = Some(true);
const MUT_REF: Option<bool> = Some(false);
const ARRAY_OF_U8: Option<bool> = Some(true);
const TUPLE_WITH_STRING: Option<bool> = Some(false);
const FN_POINTER: Option<bool> = Some(true);
const OPTION_BOX: Option<bool> = Some(false);
const RANGE: Option<bool> = Some(false);

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    // Detects `Copy` at compile time: the inherent constant wins when `T: Copy`,
    // otherwise lookup falls back to the trait's constant.
    struct Probe<T>(PhantomData<T>);
    trait Fallback {
        const IS_COPY: bool = false;
    }
    impl<T> Fallback for Probe<T> {}
    impl<T: Copy> Probe<T> {
        const IS_COPY: bool = true;
    }

    #[test]
    fn predictions() {
        assert!(Some(<Probe<char>>::IS_COPY) == CHAR, "char");
        assert!(Some(<Probe<String>>::IS_COPY) == STRING, "String");
        assert!(Some(<Probe<&'static str>>::IS_COPY) == STR_REF, "&str");
        assert!(
            Some(<Probe<&'static mut i32>>::IS_COPY) == MUT_REF,
            "&mut i32"
        );
        assert!(Some(<Probe<[u8; 4]>>::IS_COPY) == ARRAY_OF_U8, "[u8; 4]");
        assert!(
            Some(<Probe<(i32, String)>>::IS_COPY) == TUPLE_WITH_STRING,
            "(i32, String)"
        );
        assert!(
            Some(<Probe<fn(i32) -> i32>>::IS_COPY) == FN_POINTER,
            "fn(i32) -> i32"
        );
        assert!(
            Some(<Probe<Option<Box<i32>>>>::IS_COPY) == OPTION_BOX,
            "Option<Box<i32>>"
        );
        assert!(
            Some(<Probe<std::ops::Range<i32>>>::IS_COPY) == RANGE,
            "Range<i32>"
        );
    }
}
