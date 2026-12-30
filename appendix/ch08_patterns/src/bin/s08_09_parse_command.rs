//! # Answer 8.9: Matching on split input
//!
//! ## Why
//!
//! Matching `words.as_slice()` against slice patterns with literals expresses a whole grammar
//! in one table. `first, ..` or a guard rules out the empty item. `quit now` fails because
//! `["quit"]` only matches length one.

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
    let words: Vec<&str> = line.split_whitespace().collect();
    match words.as_slice() {
        ["go", direction] => {
            let direction = match *direction {
                "north" => Direction::North,
                "south" => Direction::South,
                "east" => Direction::East,
                "west" => Direction::West,
                _ => return None,
            };
            Some(Command::Go(direction))
        }
        ["take", item @ ..] if !item.is_empty() => Some(Command::Take(item.join(" "))),
        ["quit"] => Some(Command::Quit),
        _ => None,
    }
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
