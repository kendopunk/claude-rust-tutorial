//! # 2.5: Arithmetic on characters
//!
//! **Implement: replace each `todo!()`**
//!
//! Implement a Caesar cipher: shift ASCII letters by `shift` places, wrapping within the
//! alphabet and preserving case. Leave every other character alone.
//!
//! ## Hints
//!
//! 1. You can't add an integer to a `char`, but you can to a `u8`; byte literals look like
//!    `b'a'`.
//! 2. Normalize to 0..26, shift with a modulus, then move back. Mind the size of `shift`.
//!
//! Check: `cargo ex 2 5`   Run `main`: `cargo ex run 2 5`

fn caesar(text: &str, shift: u8) -> String {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shifts() {
        assert_eq!(caesar("Hello, World!", 3), "Khoor, Zruog!");
        assert_eq!(caesar("xyz", 3), "abc");
    }
    #[test]
    fn edge_cases() {
        assert_eq!(caesar("naïve", 0), "naïve");
        assert_eq!(caesar("z", 255), "u");
    }
}
