//! # 10.5: From Option to Result and back
//!
//! **Implement: replace each `todo!()`**
//!
//! `port` looks up `"port"` and parses it. A missing key and a bad value need different
//! messages: `"port not set"` and `"port is invalid: abc"`. `timeout` treats the setting as
//! optional: missing is `Ok(None)`, but an invalid value is an error.
//!
//! ## Hints
//!
//! 1. `ok_or` upgrades an `Option`, and `map_err` rewrites an error.
//! 2. For `timeout` you'll reach an `Option<Result<..>>`. There's a method that turns it inside
//!    out.
//!
//! Check: `cargo ex 10 5`   Run `main`: `cargo ex run 10 5`

use std::collections::HashMap;

type Settings = HashMap<&'static str, &'static str>;

fn port(settings: &Settings) -> Result<u16, String> {
    todo!()
}

fn timeout(settings: &Settings) -> Result<Option<u32>, String> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required() {
        assert_eq!(port(&HashMap::from([("port", "80")])), Ok(80));
        assert_eq!(port(&HashMap::new()), Err("port not set".into()));
        assert_eq!(
            port(&HashMap::from([("port", "abc")])),
            Err("port is invalid: abc".into())
        );
    }
    #[test]
    fn optional() {
        assert_eq!(timeout(&HashMap::new()), Ok(None));
        assert_eq!(timeout(&HashMap::from([("timeout", "9")])), Ok(Some(9)));
        assert_eq!(
            timeout(&HashMap::from([("timeout", "soon")])),
            Err("timeout is invalid: soon".into())
        );
    }
}
