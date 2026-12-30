//! # 18.13: JSON with serde
//!
//! **Implement: replace each `todo!()`**
//!
//! Load settings from JSON. `theme` is required; `font_size` defaults to 12 and `recent` to an
//! empty list when they're missing. `save` writes readable, indented JSON.
//!
//! ## Hints
//!
//! 1. `#[serde(default)]` uses `Default::default()`. For 12, you can name a function instead.
//! 2. `serde_json::from_reader` and `to_writer_pretty` work directly with buffered files.
//! 3. `serde_json::Error` converts to `io::Error` using `?`.
//!
//! Check: `cargo ex 18 13`   Run `main`: `cargo ex run 18 13`

use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Write};
use std::path::Path;

// Two fields need a serde attribute.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Settings {
    theme: String,
    font_size: u32,
    recent: Vec<String>,
}

fn load(path: &Path) -> io::Result<Settings> {
    todo!()
}

fn save(path: &Path, settings: &Settings) -> io::Result<()> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(file.path(), r#"{"theme": "dark"}"#).unwrap();
        let s = load(file.path()).unwrap();
        assert_eq!(
            s,
            Settings {
                theme: "dark".into(),
                font_size: 12,
                recent: vec![]
            }
        );
        std::fs::write(file.path(), "{}").unwrap();
        assert!(load(file.path()).is_err());
    }
    #[test]
    fn round_trip() {
        let file = tempfile::NamedTempFile::new().unwrap();
        let s = Settings {
            theme: "light".into(),
            font_size: 9,
            recent: vec!["a".into()],
        };
        save(file.path(), &s).unwrap();
        assert!(
            std::fs::read_to_string(file.path())
                .unwrap()
                .lines()
                .count()
                > 3
        );
        assert_eq!(load(file.path()).unwrap(), s);
    }
}
