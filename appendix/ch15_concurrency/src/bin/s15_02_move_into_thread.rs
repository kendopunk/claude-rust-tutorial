//! # Answer 15.2: Threads need to own their data
//!
//! ## Why
//!
//! `move` transfers `text` into the thread, and returning it from the closure passes it back
//! through `join`. If several threads need it at once, use `Arc`; if they don't outlive the
//! function, use `thread::scope`.

use std::thread;

fn count_vowels(text: String) -> (String, usize) {
    let handle = thread::spawn(move || {
        let count = text.chars().filter(|c| "aeiou".contains(*c)).count();
        (text, count)
    });
    handle.join().unwrap()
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
