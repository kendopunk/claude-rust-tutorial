//! # Answer 10.7: Adding context to errors
//!
//! ## Why
//!
//! A blanket impl over `Result<T, E: Display>` adds the method everywhere. The closure makes
//! the context lazy. `anyhow`'s `Context` trait works the same way, but keeps the original
//! error as the `source`.

use std::fmt::Display;

trait Context<T> {
    fn context<C: Display>(self, describe: impl FnOnce() -> C) -> Result<T, String>;
}

impl<T, E: Display> Context<T> for Result<T, E> {
    fn context<C: Display>(self, describe: impl FnOnce() -> C) -> Result<T, String> {
        self.map_err(|e| format!("{}: {e}", describe()))
    }
}

/// Parses one integer per line.
fn load(text: &str) -> Result<Vec<i32>, String> {
    text.lines()
        .enumerate()
        .map(|(i, line)| line.parse::<i32>().context(|| format!("line {}", i + 1)))
        .collect()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads() {
        assert_eq!(load("1\n2"), Ok(vec![1, 2]));
        assert_eq!(
            load("1\nx\ny"),
            Err("line 2: invalid digit found in string".into())
        );
    }
    #[test]
    fn lazy() {
        let ok: Result<i32, String> = Ok(1);
        assert_eq!(
            ok.context(|| -> &str { panic!("should not be called") }),
            Ok(1)
        );
    }
}
