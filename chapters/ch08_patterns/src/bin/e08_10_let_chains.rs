//! # 8.10: Chaining lets and conditions
//!
//! **Implement: replace each `todo!()`**
//!
//! Return the user's port if the user is an admin, the setting has the form `port=N`, and N is
//! over 1000. Use a *single* `if` with a let chain (new in edition 2024), with no nesting.
//!
//! ## Hints
//!
//! 1. `if let A = x && condition && let B = y { ... }`: later parts can use earlier bindings.
//!
//! Check: `cargo ex 8 10`   Run `main`: `cargo ex run 8 10`

struct User {
    admin: bool,
    setting: Option<String>,
}

fn admin_port(user: &User) -> Option<u16> {
    todo!()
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
