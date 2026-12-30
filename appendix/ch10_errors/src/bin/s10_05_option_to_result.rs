//! # Answer 10.5: From Option to Result and back
//!
//! ## Why
//!
//! `ok_or_else` delays building the message until it's needed. `transpose` converts
//! `Option<Result<T, E>>` to `Result<Option<T>, E>`, which is what you want for "optional, but
//! valid if present".

use std::collections::HashMap;

type Settings = HashMap<&'static str, &'static str>;

fn port(settings: &Settings) -> Result<u16, String> {
    let text = settings.get("port").ok_or("port not set")?;
    text.parse().map_err(|_| format!("port is invalid: {text}"))
}

fn timeout(settings: &Settings) -> Result<Option<u32>, String> {
    settings
        .get("timeout")
        .map(|text| {
            text.parse()
                .map_err(|_| format!("timeout is invalid: {text}"))
        })
        .transpose()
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
