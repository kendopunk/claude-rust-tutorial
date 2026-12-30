//! # 7.7: A builder that can fail
//!
//! **Implement: replace each `todo!()`**
//!
//! Implement the builder. `build` requires a recipient and a subject, reporting the first
//! missing one (`"missing recipient"`, then `"missing subject"`). The body is optional and
//! defaults to empty.
//!
//! ## Hints
//!
//! 1. `impl Into<String>` lets callers pass either `&str` or `String`.
//! 2. `Option::ok_or` combined with `?` makes `build` very short.
//!
//! Check: `cargo ex 7 7`   Run `main`: `cargo ex run 7 7`

#[derive(Debug, PartialEq)]
struct Mail {
    to: String,
    subject: String,
    body: String,
}

#[derive(Default)]
struct MailBuilder {
    to: Option<String>,
    subject: Option<String>,
    body: Option<String>,
}

impl MailBuilder {
    fn to(mut self, to: impl Into<String>) -> Self {
        todo!()
    }

    fn subject(mut self, subject: impl Into<String>) -> Self {
        todo!()
    }

    fn body(mut self, body: impl Into<String>) -> Self {
        todo!()
    }

    fn build(self) -> Result<Mail, &'static str> {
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
    fn builds() {
        let m = MailBuilder::default()
            .to("a@b.c")
            .subject(String::from("Hi"))
            .build()
            .unwrap();
        assert_eq!(
            m,
            Mail {
                to: "a@b.c".into(),
                subject: "Hi".into(),
                body: "".into()
            }
        );
        let m = MailBuilder::default()
            .subject("s")
            .to("t")
            .body("b")
            .build()
            .unwrap();
        assert_eq!(m.body, "b");
    }
    #[test]
    fn reports_missing_parts() {
        assert_eq!(MailBuilder::default().build(), Err("missing recipient"));
        assert_eq!(
            MailBuilder::default().to("x").build(),
            Err("missing subject")
        );
    }
}
