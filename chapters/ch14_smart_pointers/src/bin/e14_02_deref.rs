//! # 14.2: Implementing Deref
//!
//! **Fix it: this file does not compile yet**
//!
//! `Loud<T>` should behave like a reference to its content, so that `*x`, method calls and
//! passing `&x` to functions all work. Implement what's missing, including mutable access.
//!
//! ## Hints
//!
//! 1. Two traits from `std::ops`. The second has the first as its supertrait.
//! 2. `*x` on your type really means `*Deref::deref(&x)`.
//!
//! Check: `cargo ex 14 2`   Run `main`: `cargo ex run 14 2`

struct Loud<T>(T);

fn length(s: &str) -> usize {
    s.len()
}

fn demo() -> (usize, String, i32) {
    let mut text = Loud(String::from("hey"));
    text.push('!');
    let mut n = Loud(1);
    *n += 41;
    (length(&text), text.to_uppercase(), *n)
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derefs() {
        assert_eq!(demo(), (4, "HEY!".to_string(), 42));
    }
}
