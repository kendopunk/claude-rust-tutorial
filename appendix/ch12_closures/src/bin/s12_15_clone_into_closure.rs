//! # Answer 12.15: One value, several move closures
//!
//! ## Why
//!
//! The idiom `{ let name = Arc::clone(&name); move || ... }` makes a handle for each closure
//! while keeping its name. You'll see this constantly with threads and async tasks.

use std::sync::Arc;

type Job = Box<dyn Fn() -> String + Send>;

fn jobs(name: String) -> Vec<Job> {
    let name: Arc<str> = name.into();
    vec![
        {
            let name = Arc::clone(&name);
            Box::new(move || format!("start {name}"))
        },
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
