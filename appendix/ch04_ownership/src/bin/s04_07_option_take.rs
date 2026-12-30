//! # Answer 4.7: Taking a value from behind &mut
//!
//! ## Why
//!
//! `Option::take` leaves `None` behind, and `Option::replace` leaves `Some(new)`. This is the
//! standard way to move a field out of a struct you only have `&mut` access to.

struct Job {
    payload: Option<Vec<u8>>,
}

impl Job {
    fn start(&mut self) -> Option<Vec<u8>> {
        self.payload.take()
    }

    fn restart_with(&mut self, payload: Vec<u8>) -> Option<Vec<u8>> {
        self.payload.replace(payload)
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
