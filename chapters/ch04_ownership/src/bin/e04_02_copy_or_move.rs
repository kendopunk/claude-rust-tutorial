//! # 4.2: Which types are Copy?
//!
//! **Predict: fill in the answers *before* running anything**
//!
//! Answer `Some(true)` if values of the type are *copied* on assignment, `Some(false)` if they
//! are moved.
//!
//! ## Hints
//!
//! 1. A type can be `Copy` only if all of its parts are, and it has no `Drop`.
//! 2. What would go wrong if `&mut T` could be duplicated?
//!
//! Check: `cargo ex 4 2`   Run `main`: `cargo ex run 4 2`

use std::marker::PhantomData;

const CHAR: Option<bool> = None;
const STRING: Option<bool> = None;
const STR_REF: Option<bool> = None;
const MUT_REF: Option<bool> = None;
const ARRAY_OF_U8: Option<bool> = None;
const TUPLE_WITH_STRING: Option<bool> = None;
const FN_POINTER: Option<bool> = None;
const OPTION_BOX: Option<bool> = None;
const RANGE: Option<bool> = None;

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
