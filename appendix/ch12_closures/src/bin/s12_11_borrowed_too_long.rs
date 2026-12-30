//! # Answer 12.11: A closure that holds a borrow
//!
//! ## Why
//!
//! The closure's mutable borrow lasts from its creation to its last call. Passing the vector as
//! a parameter means it's borrowed only during each call. Closures may take parameters *and*
//! capture.

fn session(user: &str) -> Vec<String> {
    let mut log = vec![];
    let record = |log: &mut Vec<String>, what: &str| log.push(format!("{user} {what}"));
    record(&mut log, "login");
    log.push("---".to_string());
    record(&mut log, "logout");
    log
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logs() {
        assert_eq!(session("ann"), ["ann login", "---", "ann logout"]);
    }
}
