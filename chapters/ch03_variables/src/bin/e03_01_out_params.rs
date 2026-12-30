//! # 3.1: Mutability at both ends
//!
//! **Fix it: this file does not compile yet**
//!
//! `add_defaults` should append to the caller's vector. Several `mut`s are missing, and they
//! don't all mean the same thing.
//!
//! ## Hints
//!
//! 1. There is a difference between a mutable *binding* and a mutable *reference*.
//! 2. Fix the signature first, then follow the errors to the call site.
//!
//! Check: `cargo ex 3 1`   Run `main`: `cargo ex run 3 1`

fn add_defaults(flags: &Vec<String>) {
    flags.push("--color".to_string());
    flags.push("--verbose".to_string());
}

fn build(user_flag: &str) -> Vec<String> {
    let flags = vec![user_flag.to_string()];
    add_defaults(&flags);
    flags
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appends() {
        assert_eq!(build("--fast"), ["--fast", "--color", "--verbose"]);
    }
}
