//! # 15.7: Send and Sync
//!
//! **Predict: fill in the answers *before* running anything**
//!
//! Which types are `Send` (may be moved to another thread) and which are `Sync` (may be shared
//! by reference)? Fill in `Some((send, sync))`.
//!
//! ## Hints
//!
//! 1. `T: Sync` means exactly that `&T: Send`.
//! 2. What happens if two threads clone the same `Rc`, or `set` the same `Cell`?
//! 3. A `Mutex` hands out exclusive access, so what must its content satisfy?
//!
//! Check: `cargo ex 15 7`   Run `main`: `cargo ex run 15 7`

use std::cell::Cell;
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard};

type Answer = Option<(bool, bool)>; // (Send, Sync)

const RC: Answer = None;
const CELL: Answer = None;
const MUTEX_CELL: Answer = None;
const ARC_CELL: Answer = None;
const MUTEX_GUARD: Answer = None;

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
