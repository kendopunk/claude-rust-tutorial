//! # 7.6: Implementing Default by hand
//!
//! **Implement: replace each `todo!()`**
//!
//! Derived `Default` would give port 0 and no workers. Provide useful defaults: host
//! `"127.0.0.1"`, port 8080, 4 workers, and TLS off. Then write `public`, which differs from
//! the default only in having the host `"0.0.0.0"` and TLS on.
//!
//! ## Hints
//!
//! 1. Which syntax lets `public` mention only what's different?
//!
//! Check: `cargo ex 7 6`   Run `main`: `cargo ex run 7 6`

#[derive(Debug, PartialEq)]
struct ServerConfig {
    host: String,
    port: u16,
    workers: usize,
    tls: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        todo!()
    }
}

impl ServerConfig {
    fn public() -> Self {
        todo!()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let c = ServerConfig::default();
        assert_eq!(
            (c.host.as_str(), c.port, c.workers, c.tls),
            ("127.0.0.1", 8080, 4, false)
        );
    }
    #[test]
    fn public() {
        let c = ServerConfig::public();
        assert_eq!(
            (c.host.as_str(), c.port, c.workers, c.tls),
            ("0.0.0.0", 8080, 4, true)
        );
    }
}
