//! # 4.4: Moving out of part of a struct
//!
//! **Fix it: this file does not compile yet**
//!
//! After moving `subject` out, the struct is only partly there. Reorder the work (no clones,
//! and no changes to `render` or the struct).
//!
//! ## Hints
//!
//! 1. Which operation needs the *whole* struct?
//! 2. Borrow the whole while you still have it; take it apart last.
//!
//! Check: `cargo ex 4 4`   Run `main`: `cargo ex run 4 4`

struct Email {
    subject: String,
    body: String,
}

fn render(email: &Email) -> String {
    format!("{}\n\n{}", email.subject, email.body)
}

/// Returns (subject, body, rendered).
fn archive(email: Email) -> (String, String, String) {
    let subject = email.subject;
    let rendered = render(&email);
    (subject, email.body, rendered)
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archives() {
        let mail = Email {
            subject: "Hi".into(),
            body: "Bye".into(),
        };
        assert_eq!(
            archive(mail),
            ("Hi".into(), "Bye".into(), "Hi\n\nBye".into())
        );
    }
}
