//! # 15.2: Threads need to own their data
//!
//! **Fix it: this file does not compile yet**
//!
//! The spawned thread might outlive this function, so it can't borrow locals. Fix
//! `count_vowels` so that `text` can still be returned afterwards. Don't copy the text, and
//! don't use scoped threads.
//!
//! ## Hints
//!
//! 1. Moving gets the data in. How can the thread give it back?
//!
//! Check: `cargo ex 15 2`   Run `main`: `cargo ex run 15 2`

use std::thread;

fn count_vowels(text: String) -> (String, usize) {
    let handle = thread::spawn(|| text.chars().filter(|c| "aeiou".contains(*c)).count());
    let count = handle.join().unwrap();
    (text, count)
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        assert_eq!(count_vowels("education".into()), ("education".into(), 5));
    }
}
