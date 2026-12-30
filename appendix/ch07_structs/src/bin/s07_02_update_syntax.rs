//! # Answer 7.2: What `..base` moves
//!
//! ## Why
//!
//! `..base` takes each unlisted field individually. `retries` and `verbose` are Copy, but
//! `region` is moved, leaving `base` partially moved. Listing `region: base.region.clone()`
//! clones a single field, whereas `..base.clone()` would clone `name` too, only to throw it
//! away.

#[derive(Debug, Clone, PartialEq)]
struct Config {
    name: String,
    region: String,
    retries: u32,
    verbose: bool,
}

/// Returns the original and a renamed variant.
fn derive_config(base: Config, name: &str) -> (Config, Config) {
    let derived = Config {
        name: name.to_string(),
        region: base.region.clone(),
        ..base
    };
    (base, derived)
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives() {
        let base = Config {
            name: "a".into(),
            region: "eu".into(),
            retries: 2,
            verbose: true,
        };
        let (old, new) = derive_config(base.clone(), "b");
        assert_eq!(old, base);
        assert_eq!(
            new,
            Config {
                name: "b".into(),
                ..base
            }
        );
    }
}
