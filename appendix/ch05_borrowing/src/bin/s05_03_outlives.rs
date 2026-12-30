//! # Answer 5.3: Borrowed value does not live long enough
//!
//! ## Why
//!
//! A reference may not outlive its referent. `extra` owned the string but died at the end of
//! the inner block, while `result` was used afterwards. Declaring the owner in the outer scope
//! makes it live long enough.

fn newest(names: &[String], include_extra: bool) -> usize {
    let extra = String::from("extra-long-name");
    let result: &str;
    {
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
