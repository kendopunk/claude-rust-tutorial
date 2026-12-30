//! # 18.11: Errors that vanish on drop
//!
//! **Debug: it compiles, but it misbehaves**
//!
//! `save` reports success even though the disk is full. (`FullDisk` simulates that.) Find out
//! where the error goes, and make `save` return it.
//!
//! ## Hints
//!
//! 1. When does a `BufWriter` really write such a small amount of data?
//! 2. `drop` can't return a `Result`.
//!
//! Check: `cargo ex 18 11`   Run `main`: `cargo ex run 18 11`

use std::io::{self, BufWriter, Write};

fn save(target: impl Write, lines: &[&str]) -> io::Result<()> {
    let mut out = BufWriter::new(target);
    for line in lines {
        writeln!(out, "{line}")?;
    }
    Ok(())
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FullDisk;
    impl Write for FullDisk {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::ErrorKind::StorageFull.into())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    #[test]
    fn reports_full_disk() {
        assert_eq!(
            save(FullDisk, &["x"]).unwrap_err().kind(),
            io::ErrorKind::StorageFull
        );
    }
    #[test]
    fn saves() {
        let mut out = vec![];
        save(&mut out, &["a", "b"]).unwrap();
        assert_eq!(out, b"a\nb\n");
    }
}
