//! # 15.6: `Rc` cannot be sent between threads safely
//!
//! **Fix it: this file does not compile yet**
//!
//! Fix the types so that the counter can be shared across threads. The structure of the code
//! can stay as it is.
//!
//! ## Hints
//!
//! 1. Every single-threaded smart pointer here has a thread-safe counterpart.
//! 2. `Rc` isn't `Send` because of its counter; `RefCell` isn't `Sync` because of its borrow
//!    flag.
//!
//! Check: `cargo ex 15 6`   Run `main`: `cargo ex run 15 6`

use std::cell::RefCell;
use std::rc::Rc;
use std::thread;

fn count_to(threads: u32, each: u32) -> u32 {
    let counter = Rc::new(RefCell::new(0));
    let mut handles = vec![];
    for _ in 0..threads {
        let counter = Rc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..each {
                *counter.borrow_mut() += 1;
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    let total = *counter.borrow();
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
