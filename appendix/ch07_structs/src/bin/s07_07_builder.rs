//! # Answer 7.7: A builder that can fail
//!
//! ## Why
//!
//! Required parts are `Option`s inside the builder, and `build` turns them into plain fields,
//! so the finished `Mail` can't be incomplete. Consuming `self` allows moving the strings
//! without cloning.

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
        self.to = Some(to.into());
        self
    }

    fn subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = Some(subject.into());
        self
    }

    fn body(mut self, body: impl Into<String>) -> Self {
        self.body = Some(body.into());
        self
    }

    fn build(self) -> Result<Mail, &'static str> {
        Ok(Mail {
            to: self.to.ok_or("missing recipient")?,
            subject: self.subject.ok_or("missing subject")?,
            body: self.body.unwrap_or_default(),
        })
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
