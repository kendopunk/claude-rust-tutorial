//! # Answer 18.13: JSON with serde
//!
//! ## Why
//!
//! Defaults keep old config files loadable after you add fields. Don't pass a bare `File` to
//! `from_reader`, since it reads byte by byte: wrap it in a `BufReader`, or use `from_str`.

use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Write};
use std::path::Path;

fn default_font_size() -> u32 {
    12
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Settings {
    theme: String,
    #[serde(default = "default_font_size")]
    font_size: u32,
    #[serde(default)]
    recent: Vec<String>,
}

fn load(path: &Path) -> io::Result<Settings> {
    Ok(serde_json::from_reader(BufReader::new(File::open(path)?))?)
}

fn save(path: &Path, settings: &Settings) -> io::Result<()> {
    let mut out = BufWriter::new(File::create(path)?);
    serde_json::to_writer_pretty(&mut out, settings)?;
    out.flush()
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
