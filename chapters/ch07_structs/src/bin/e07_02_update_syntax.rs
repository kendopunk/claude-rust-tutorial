//! # 7.2: What `..base` moves
//!
//! **Fix it: this file does not compile yet**
//!
//! `derive_config` uses struct update syntax and then needs `base` again. Fix it with the least
//! possible cloning.
//!
//! ## Hints
//!
//! 1. `..base` moves or copies only the fields you didn't list.
//! 2. Which of the remaining fields isn't `Copy`?
//!
//! Check: `cargo ex 7 2`   Run `main`: `cargo ex run 7 2`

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
