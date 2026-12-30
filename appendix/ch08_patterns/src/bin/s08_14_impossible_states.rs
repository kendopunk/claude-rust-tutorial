//! # Answer 8.14: Making illegal states unrepresentable
//!
//! ## Why
//!
//! The struct has 2 x 2 x 2 x 2 = 16 shapes and only 3 are meaningful. The enum has exactly
//! those 3, so code using it needs no "this can't happen" branches. Convert once at the
//! boundary.

struct OldPayment {
    paid: bool,
    refunded: bool,
    receipt: Option<String>,
    reason: Option<String>,
}

#[derive(Debug, PartialEq)]
enum Payment {
    Pending,
    Paid { receipt: String },
    Refunded { receipt: String, reason: String },
}

fn upgrade(old: OldPayment) -> Option<Payment> {
    match (old.paid, old.refunded, old.receipt, old.reason) {
        (false, false, None, None) => Some(Payment::Pending),
        (true, false, Some(receipt), None) => Some(Payment::Paid { receipt }),
        (false, true, Some(receipt), Some(reason)) => Some(Payment::Refunded { receipt, reason }),
        _ => None,
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn old(
        paid: bool,
        refunded: bool,
        receipt: Option<&str>,
        reason: Option<&str>,
    ) -> Option<Payment> {
        upgrade(OldPayment {
            paid,
            refunded,
            receipt: receipt.map(Into::into),
            reason: reason.map(Into::into),
        })
    }
    #[test]
    fn valid() {
        assert_eq!(old(false, false, None, None), Some(Payment::Pending));
        assert_eq!(
            old(true, false, Some("r"), None),
            Some(Payment::Paid {
                receipt: "r".into()
            })
        );
        assert_eq!(
            old(false, true, Some("r"), Some("late")),
            Some(Payment::Refunded {
                receipt: "r".into(),
                reason: "late".into()
            })
        );
    }
    #[test]
    fn invalid() {
        assert_eq!(old(true, true, Some("r"), Some("x")), None);
        assert_eq!(old(true, false, None, None), None);
        assert_eq!(old(false, false, Some("r"), None), None);
        assert_eq!(old(false, true, Some("r"), None), None);
    }
}
