//! # 8.14: Making illegal states unrepresentable
//!
//! **Implement: replace each `todo!()`**
//!
//! `OldPayment` allows nonsense, such as a paid order with no receipt or both flags set.
//! Convert it to the enum, rejecting inconsistent data with `None`. Valid combinations: no
//! flags and no fields set; paid with a receipt only; refunded (not `paid`) with a receipt and
//! a reason.
//!
//! ## Hints
//!
//! 1. Match on a tuple of all four fields, moving the strings out.
//! 2. How many arms does the catch-all save you?
//!
//! Check: `cargo ex 8 14`   Run `main`: `cargo ex run 8 14`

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
    todo!()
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
