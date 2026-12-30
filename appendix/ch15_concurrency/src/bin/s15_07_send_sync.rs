//! # Answer 15.7: Send and Sync
//!
//! ## Why
//!
//! `Rc`: neither (non-atomic count). `Cell<i32>`: Send, but unsynchronized writes through `&`
//! make it not Sync. `Mutex<Cell<i32>>`: both, because Mutex turns Send content into something
//! Sync. `Arc<Cell<i32>>`: neither, as Arc requires `T: Send + Sync`. `MutexGuard`: not Send
//! (some systems demand unlocking on the locking thread), but Sync.

use std::cell::Cell;
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard};

type Answer = Option<(bool, bool)>; // (Send, Sync)

const RC: Answer = Some((false, false));
const CELL: Answer = Some((true, false));
const MUTEX_CELL: Answer = Some((true, true));
const ARC_CELL: Answer = Some((false, false));
const MUTEX_GUARD: Answer = Some((false, true));

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    // The inherent constants win when the bound holds; otherwise the trait's do.
    struct Probe<T>(PhantomData<T>);
    trait Fallback {
        const SEND: bool = false;
        const SYNC: bool = false;
    }
    impl<T> Fallback for Probe<T> {}
    impl<T: Send> Probe<T> {
        const SEND: bool = true;
    }
    impl<T: Sync> Probe<T> {
        const SYNC: bool = true;
    }
    macro_rules! check {
        ($t:ty, $answer:expr) => {
            assert!(
                Some((<Probe<$t>>::SEND, <Probe<$t>>::SYNC)) == $answer,
                stringify!($t)
            );
        };
    }
    #[test]
    fn predictions() {
        check!(Rc<i32>, RC);
        check!(Cell<i32>, CELL);
        check!(Mutex<Cell<i32>>, MUTEX_CELL);
        check!(Arc<Cell<i32>>, ARC_CELL);
        check!(MutexGuard<'static, i32>, MUTEX_GUARD);
    }
}
