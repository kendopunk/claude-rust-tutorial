//! # 5.3: Borrowed value does not live long enough
//!
//! **Fix it: this file does not compile yet**
//!
//! Make `newest` compile by moving a single declaration.
//!
//! ## Hints
//!
//! 1. Compare the scope that owns the data with the scope where the reference is used.
//!
//! Check: `cargo ex 5 3`   Run `main`: `cargo ex run 5 3`

fn newest(names: &[String], include_extra: bool) -> usize {
    let result: &str;
    {
        let extra = String::from("extra-long-name");
        result = match names.last() {
            Some(name) if !include_extra => name,
            _ => &extra,
        };
    }
    result.len()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths() {
        assert_eq!(newest(&["abc".into()], false), 3);
        assert_eq!(newest(&["abc".into()], true), 15);
        assert_eq!(newest(&[], false), 15);
    }
}
