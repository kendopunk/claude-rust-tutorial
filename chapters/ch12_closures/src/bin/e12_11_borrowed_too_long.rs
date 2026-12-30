//! # 12.11: A closure that holds a borrow
//!
//! **Fix it: this file does not compile yet**
//!
//! `record` borrows `log` mutably for as long as it's still used later. Fix the function
//! without removing any calls and without changing the resulting order.
//!
//! ## Hints
//!
//! 1. Where is the *last* use of `record`?
//! 2. A closure can take what it needs as a parameter instead of capturing it.
//!
//! Check: `cargo ex 12 11`   Run `main`: `cargo ex run 12 11`

fn session(user: &str) -> Vec<String> {
    let mut log = vec![];
    let mut record = |what: &str| log.push(format!("{user} {what}"));
    record("login");
    log.push("---".to_string());
    record("logout");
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
