//! # Answer 4.4: Moving out of part of a struct
//!
//! ## Why
//!
//! Moving one field out leaves the struct partially moved. The other fields are still usable
//! individually, but nothing can touch the struct as a whole. Render first, then destructure.
//! Note that partial moves aren't allowed at all if the type implements `Drop`.

struct Email {
    subject: String,
    body: String,
}

fn render(email: &Email) -> String {
    format!("{}\n\n{}", email.subject, email.body)
}

/// Returns (subject, body, rendered).
fn archive(email: Email) -> (String, String, String) {
    let rendered = render(&email);
    let Email { subject, body } = email;
    (subject, body, rendered)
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
