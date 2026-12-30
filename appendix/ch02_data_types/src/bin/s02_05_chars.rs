//! # Answer 2.5: Arithmetic on characters
//!
//! ## Why
//!
//! `char` is a Unicode scalar value, so arithmetic goes through an integer type. Reducing
//! `shift % 26` first keeps the `u8` sum below 52, so it can't overflow.

fn caesar(text: &str, shift: u8) -> String {
    text.chars()
        .map(|c| {
            let base = match c {
                'a'..='z' => b'a',
                'A'..='Z' => b'A',
                _ => return c,
            };
            ((c as u8 - base + shift % 26) % 26 + base) as char
        })
        .collect()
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
