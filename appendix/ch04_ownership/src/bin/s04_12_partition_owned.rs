//! # Answer 4.12: Sorting into two piles
//!
//! ## Why
//!
//! `into_iter` hands over each `String`, and `partition` moves it to one side or the other. The
//! closure sees `&String`, so it can look but not take.

fn split_tasks(tasks: Vec<String>) -> (Vec<String>, Vec<String>) {
    tasks.into_iter().partition(|t| t.starts_with("x "))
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
