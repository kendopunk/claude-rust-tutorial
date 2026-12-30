//! # Answer 8.10: Chaining lets and conditions
//!
//! ## Why
//!
//! Let chains mix `let` patterns and boolean conditions with `&&`, from left to right, and stop
//! at the first failure. They need edition 2024 (Rust 1.88+). Before that you'd nest `if let`s
//! or match on a tuple.

struct User {
    admin: bool,
    setting: Option<String>,
}

fn admin_port(user: &User) -> Option<u16> {
    if user.admin
        && let Some(setting) = &user.setting
        && let Some(value) = setting.strip_prefix("port=")
        && let Ok(port) = value.parse()
        && port > 1000
    {
        Some(port)
    } else {
        None
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(admin: bool, setting: Option<&str>) -> User {
        User {
            admin,
            setting: setting.map(String::from),
        }
    }
    #[test]
    fn ports() {
        assert_eq!(admin_port(&user(true, Some("port=8080"))), Some(8080));
        assert_eq!(admin_port(&user(false, Some("port=8080"))), None);
        assert_eq!(admin_port(&user(true, Some("port=80"))), None);
        assert_eq!(admin_port(&user(true, Some("host=8080"))), None);
        assert_eq!(admin_port(&user(true, None)), None);
    }
}
