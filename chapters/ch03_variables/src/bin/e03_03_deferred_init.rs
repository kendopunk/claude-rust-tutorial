//! # 3.3: Declared now, initialized later
//!
//! **Fix it: this file does not compile yet**
//!
//! Rust lets you declare a variable without a value, provided it can prove the variable is
//! initialized before use. Fix `describe` so negative temperatures give `"freezing"`. Do not
//! add `mut`, and do not initialize at the declaration.
//!
//! ## Hints
//!
//! 1. Which path reaches the last line without assigning?
//! 2. Assigning exactly once on every path doesn't count as mutation.
//!
//! Check: `cargo ex 3 3`   Run `main`: `cargo ex run 3 3`

fn describe(celsius: i32) -> String {
    let label;
    if celsius > 25 {
        label = "hot";
    } else if celsius >= 0 {
        label = "mild";
    }
    format!("{celsius}C is {label}")
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels() {
        assert_eq!(describe(30), "30C is hot");
        assert_eq!(describe(0), "0C is mild");
        assert_eq!(describe(-5), "-5C is freezing");
    }
}
