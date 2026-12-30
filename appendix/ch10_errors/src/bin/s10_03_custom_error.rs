//! # Answer 10.3: A proper error type
//!
//! ## Why
//!
//! Structured variants let callers react in code (`shortfall`), while `Display` is for humans.
//! By convention messages are lowercase with no trailing period, so they compose. `thiserror`
//! generates this boilerplate.

use std::{error::Error, fmt};

#[derive(Debug, PartialEq)]
enum WithdrawError {
    NotPositive,
    Insufficient { shortfall: i64 },
}

impl fmt::Display for WithdrawError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WithdrawError::NotPositive => write!(f, "amount must be positive"),
            WithdrawError::Insufficient { shortfall } => write!(f, "need {shortfall} more"),
        }
    }
}

impl Error for WithdrawError {}

/// Returns the new balance.
fn withdraw(balance: i64, amount: i64) -> Result<i64, WithdrawError> {
    if amount <= 0 {
        return Err(WithdrawError::NotPositive);
    }
    if amount > balance {
        return Err(WithdrawError::Insufficient {
            shortfall: amount - balance,
        });
    }
    Ok(balance - amount)
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn withdraws() {
        assert_eq!(withdraw(100, 30), Ok(70));
        assert_eq!(withdraw(100, 100), Ok(0));
        assert_eq!(withdraw(100, 0), Err(WithdrawError::NotPositive));
        assert_eq!(
            withdraw(100, 130),
            Err(WithdrawError::Insufficient { shortfall: 30 })
        );
    }
    #[test]
    fn is_a_real_error() {
        let e: Box<dyn Error> = Box::new(withdraw(0, 30).unwrap_err());
        assert_eq!(e.to_string(), "need 30 more");
        assert_eq!(
            withdraw(0, -1).unwrap_err().to_string(),
            "amount must be positive"
        );
    }
}
