//! # Answer 3.1: Mutability at both ends
//!
//! ## Why
//!
//! Three places must agree: the variable must be `mut` to be borrowed mutably, the borrow must
//! be `&mut`, and the parameter type must be `&mut Vec`. The parameter *binding* itself needn't
//! be `mut`, since we never point it at a different vector.

fn add_defaults(flags: &mut Vec<String>) {
    flags.push("--color".to_string());
    flags.push("--verbose".to_string());
}

fn build(user_flag: &str) -> Vec<String> {
    let mut flags = vec![user_flag.to_string()];
    add_defaults(&mut flags);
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
