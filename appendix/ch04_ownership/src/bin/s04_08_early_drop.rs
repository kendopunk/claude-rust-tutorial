//! # Answer 4.8: Releasing something early
//!
//! ## Why
//!
//! `drop(permit)` is just a function that takes ownership and does nothing, so the value dies
//! there. An inner block works too. The same technique matters with `MutexGuard`.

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
    drop(permit);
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
