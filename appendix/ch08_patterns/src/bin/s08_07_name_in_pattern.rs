//! # Answer 8.7: The pattern that matches everything
//!
//! ## Why
//!
//! `quit` in the pattern is a *new variable* that matches anything, and it shadows the outer
//! one. Patterns can refer to constants (by path) but not to run-time variables. Use a `const`,
//! a literal, or a guard: `c if c == quit`.

fn command(input: char) -> &'static str {
    const QUIT: char = 'q';
    match input {
        QUIT => "quitting",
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
