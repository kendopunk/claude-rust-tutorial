//! # 4.12: Sorting into two piles
//!
//! **Implement: replace each `todo!()`**
//!
//! Split tasks into (done, pending) by whether they start with `"x "`. Move the strings: the
//! test compares buffer addresses.
//!
//! ## Hints
//!
//! 1. Which iterator over a `Vec<String>` yields `String` rather than `&String`?
//! 2. There's an iterator method that builds two collections at once.
//!
//! Check: `cargo ex 4 12`   Run `main`: `cargo ex run 4 12`

fn split_tasks(tasks: Vec<String>) -> (Vec<String>, Vec<String>) {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_without_cloning() {
        let tasks: Vec<String> = ["x wash", "cook", "x shop"].map(String::from).to_vec();
        let ptrs: Vec<_> = tasks.iter().map(|t| t.as_ptr()).collect();
        let (done, pending) = split_tasks(tasks);
        assert_eq!(done, ["x wash", "x shop"]);
        assert_eq!(pending, ["cook"]);
        assert_eq!(
            [done[0].as_ptr(), pending[0].as_ptr(), done[1].as_ptr()],
            ptrs[..]
        );
    }
}
