//! # 3.11: Same name, new type
//!
//! **Fix it: this file does not compile yet**
//!
//! Fix `average` with shadowing, so that the name `input` is reused at each stage and no
//! binding is `mut`.
//!
//! ## Hints
//!
//! 1. Assignment can change a variable's value, but never one other property of it.
//!
//! Check: `cargo ex 3 11`   Run `main`: `cargo ex run 3 11`

/// Averages comma-separated numbers; anything unparsable is ignored.
fn average(input: &str) -> Option<f64> {
    input = input.trim();
    input = input
        .split(',')
        .filter_map(|n| n.trim().parse().ok())
        .collect::<Vec<f64>>();
    if input.is_empty() {
        return None;
    }
    Some(input.iter().sum::<f64>() / input.len() as f64)
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn averages() {
        assert_eq!(average(" 1, 2, x, 6 "), Some(3.0));
        assert_eq!(average("  "), None);
    }
}
