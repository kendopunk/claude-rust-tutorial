//! # 12.15: One value, several move closures
//!
//! **Fix it: this file does not compile yet**
//!
//! Each closure needs its own handle on `name`, but the first `move` takes the only one. Use
//! `Arc` so that the text itself isn't copied.
//!
//! ## Hints
//!
//! 1. `Arc::clone` copies a pointer, not the data.
//! 2. Clone *before* the closure and shadow the name in a small block.
//!
//! Check: `cargo ex 12 15`   Run `main`: `cargo ex run 12 15`

use std::sync::Arc;

type Job = Box<dyn Fn() -> String + Send>;

fn jobs(name: String) -> Vec<Job> {
    vec![
        Box::new(move || format!("start {name}")),
        Box::new(move || format!("stop {name}")),
    ]
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_jobs() {
        let out: Vec<String> = jobs("db".into())
            .into_iter()
            .map(|job| std::thread::spawn(job).join().unwrap())
            .collect();
        assert_eq!(out, ["start db", "stop db"]);
    }
}
