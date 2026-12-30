//! # Answer 15.6: `Rc` cannot be sent between threads safely
//!
//! ## Why
//!
//! `Rc` -> `Arc` (atomic counts), and `RefCell` -> `Mutex` (blocking instead of panicking). The
//! compiler rejects the original through the auto traits `Send` and `Sync`, so data races are
//! ruled out before running.

use std::sync::{Arc, Mutex};
use std::thread;

fn count_to(threads: u32, each: u32) -> u32 {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..threads {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..each {
                *counter.lock().unwrap() += 1;
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    let total = *counter.lock().unwrap();
    total
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        assert_eq!(count_to(4, 1000), 4000);
    }
}
