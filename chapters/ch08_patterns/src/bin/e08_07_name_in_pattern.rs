//! # 8.7: The pattern that matches everything
//!
//! **Debug: it compiles, but it misbehaves**
//!
//! `command` compares its input with a constant, but it compiles with warnings and always gives
//! the same answer. Read the warnings, then fix it.
//!
//! ## Hints
//!
//! 1. In a pattern, what does a plain lowercase identifier mean?
//! 2. How does the compiler distinguish a constant from a new binding?
//!
//! Check: `cargo ex 8 7`   Run `main`: `cargo ex run 8 7`

fn command(input: char) -> &'static str {
    let quit = 'q';
    match input {
        quit => "quitting",
        _ => "unknown",
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quits() {
        assert_eq!(command('q'), "quitting");
    }
    #[test]
    fn others() {
        assert_eq!(command('x'), "unknown");
    }
}
