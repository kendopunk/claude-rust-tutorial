//! # 8.9: Matching on split input
//!
//! **Implement: replace each `todo!()`**
//!
//! Parse the commands `go <north|south|east|west>`, `take <item...>` (the item may have several
//! words) and `quit`. Words are separated by whitespace, and a missing or unexpected argument
//! is `None`.
//!
//! ## Hints
//!
//! 1. Collect the words into a `Vec<&str>` and match on it as a slice.
//! 2. `["take", item @ ..]` also matches with no items. How can you require at least one?
//!
//! Check: `cargo ex 8 9`   Run `main`: `cargo ex run 8 9`

#[derive(Debug, PartialEq)]
enum Direction {
    North,
    South,
    East,
    West,
}

#[derive(Debug, PartialEq)]
enum Command {
    Go(Direction),
    Take(String),
    Quit,
}

fn parse(line: &str) -> Option<Command> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        assert_eq!(parse(" go  west "), Some(Command::Go(Direction::West)));
        assert_eq!(
            parse("take rusty   key"),
            Some(Command::Take("rusty key".into()))
        );
        assert_eq!(parse("quit"), Some(Command::Quit));
    }
    #[test]
    fn rejects() {
        for bad in [
            "",
            "go",
            "go up",
            "go north fast",
            "take",
            "quit now",
            "Quit",
        ] {
            assert_eq!(parse(bad), None, "input {bad:?}");
        }
    }
}
