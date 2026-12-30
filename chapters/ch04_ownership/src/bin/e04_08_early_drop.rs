//! # 4.8: Releasing something early
//!
//! **Debug: it compiles, but it misbehaves**
//!
//! `Permit` returns its slot to the pool when dropped. `run` needs the slot free *before* it
//! calls `available` at the end, but currently it isn't. Fix `run`, keeping `pool.acquire()`
//! and the call to `work` in this order.
//!
//! ## Hints
//!
//! 1. The permit lives until the end of the function. How can you end a value's life sooner?
//! 2. You can't call `.drop()` directly, but there's a function in the prelude.
//!
//! Check: `cargo ex 4 8`   Run `main`: `cargo ex run 4 8`

use std::cell::Cell;

struct Pool {
    free: Cell<u32>,
}

struct Permit<'a>(&'a Pool);

impl Pool {
    fn acquire(&self) -> Permit<'_> {
        self.free.set(self.free.get() - 1);
        Permit(self)
    }
    fn available(&self) -> u32 {
        self.free.get()
    }
}

impl Drop for Permit<'_> {
    fn drop(&mut self) {
        self.0.free.set(self.0.free.get() + 1);
    }
}

fn work(_: &Permit) {}

/// Returns the number of free slots after the work is done.
fn run(pool: &Pool) -> u32 {
    let permit = pool.acquire();
    work(&permit);
    pool.available()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_is_released_in_time() {
        let pool = Pool { free: Cell::new(3) };
        assert_eq!(run(&pool), 3);
        assert_eq!(pool.available(), 3);
    }
}
