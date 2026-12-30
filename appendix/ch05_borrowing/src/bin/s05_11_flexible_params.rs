//! # Answer 5.11: Accept the most general borrow
//!
//! ## Why
//!
//! `&String` coerces to `&str` and `&Vec<T>` to `&[T]` (deref coercion), but not the other way.
//! Taking the slice types accepts everything and avoids forcing callers to allocate. Clippy:
//! `ptr_arg`.

fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|w| w.chars().next())
        .collect()
}

fn spread(values: &[i32]) -> i32 {
    let max = values.iter().max().copied().unwrap_or(0);
    let min = values.iter().min().copied().unwrap_or(0);
    max - min
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_anything_stringy() {
        assert_eq!(initials("Grace Brewster Hopper"), "GBH");
        assert_eq!(initials(&String::from("Al")), "A");
    }
    #[test]
    fn accepts_anything_slicy() {
        assert_eq!(spread(&[3, 10, 5]), 7);
        assert_eq!(spread(&vec![1, 2, 3][1..]), 1);
    }
}
