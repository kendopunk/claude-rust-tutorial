//! # Answer 14.2: Implementing Deref
//!
//! ## Why
//!
//! Deref coercion turns `&Loud<String>` into `&String` and then into `&str`. Reserve `Deref`
//! for types that really are pointers or transparent wrappers; using it to imitate inheritance
//! confuses readers.

struct Loud<T>(T);

impl<T> std::ops::Deref for Loud<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T> std::ops::DerefMut for Loud<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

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
