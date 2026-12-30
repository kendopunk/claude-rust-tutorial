//! # Answer 18.11: Errors that vanish on drop
//!
//! ## Why
//!
//! The data sits in the buffer until `drop`, which tries to write it and discards any error.
//! Always call `flush` (or `into_inner`) on a `BufWriter` at the end. For durability across
//! power loss, call `File::sync_all` too.

use std::io::{self, BufWriter, Write};

fn save(target: impl Write, lines: &[&str]) -> io::Result<()> {
    let mut out = BufWriter::new(target);
    for line in lines {
        writeln!(out, "{line}")?;
    }
    out.flush()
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
