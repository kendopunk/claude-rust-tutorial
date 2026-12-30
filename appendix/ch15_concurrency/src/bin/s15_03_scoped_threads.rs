//! # Answer 15.3: Borrowing with scoped threads
//!
//! ## Why
//!
//! Since the scope joins all its threads, they may borrow from the stack. `chunks_mut` gives
//! each thread exclusive access to a separate region, so no lock is needed.

use std::thread;

/// Assume `threads > 0`.
fn double_all(values: &mut [i32], threads: usize) {
    let size = values.len().div_ceil(threads).max(1);
    thread::scope(|s| {
        for chunk in values.chunks_mut(size) {
            s.spawn(move || chunk.iter_mut().for_each(|v| *v *= 2));
        }
    });
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubles() {
        let mut v: Vec<i32> = (0..10).collect();
        double_all(&mut v, 3);
        assert_eq!(v, (0..10).map(|x| x * 2).collect::<Vec<_>>());
        double_all(&mut v[..1], 8);
        double_all(&mut [], 4);
    }
}
