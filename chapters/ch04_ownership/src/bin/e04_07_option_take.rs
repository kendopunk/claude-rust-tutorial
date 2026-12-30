//! # 4.7: Taking a value from behind &mut
//!
//! **Implement: replace each `todo!()`**
//!
//! A job can be started only once. `start` hands over the payload the first time and returns
//! `None` from then on. `restart_with` installs a new payload and returns any unused old one.
//!
//! ## Hints
//!
//! 1. `Option` has methods that mirror `std::mem::take` and `std::mem::replace`.
//!
//! Check: `cargo ex 4 7`   Run `main`: `cargo ex run 4 7`

struct Job {
    payload: Option<Vec<u8>>,
}

impl Job {
    fn start(&mut self) -> Option<Vec<u8>> {
        todo!()
    }

    fn restart_with(&mut self, payload: Vec<u8>) -> Option<Vec<u8>> {
        todo!()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_once() {
        let mut job = Job {
            payload: Some(vec![1]),
        };
        assert_eq!(job.start(), Some(vec![1]));
        assert_eq!(job.start(), None);
    }
    #[test]
    fn restarts() {
        let mut job = Job {
            payload: Some(vec![1]),
        };
        assert_eq!(job.restart_with(vec![2]), Some(vec![1]));
        assert_eq!(job.start(), Some(vec![2]));
        assert_eq!(job.restart_with(vec![3]), None);
    }
}
