//! # Answer 3.3: Declared now, initialized later
//!
//! ## Why
//!
//! Definite-initialization analysis checks every path. With a final `else`, each path assigns
//! exactly once, so no `mut` is needed. Writing `let label = if ... { } else { }` is more
//! idiomatic; deferred init is most useful when a value must outlive an inner scope.

fn describe(celsius: i32) -> String {
    let label;
    if celsius > 25 {
        label = "hot";
    } else if celsius >= 0 {
        label = "mild";
    } else {
        label = "freezing";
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
