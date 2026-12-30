//! # Answer 7.6: Implementing Default by hand
//!
//! ## Why
//!
//! Implement `Default` by hand when the zero-ish derived values aren't meaningful.
//! `..Default::default()` fills in the rest, so adding a field later doesn't break `public`.

#[derive(Debug, PartialEq)]
struct ServerConfig {
    host: String,
    port: u16,
    workers: usize,
    tls: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 8080,
            workers: 4,
            tls: false,
        }
    }
}

impl ServerConfig {
    fn public() -> Self {
        Self {
            host: "0.0.0.0".to_string(),
            tls: true,
            ..Default::default()
        }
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
