//! # 7.3: &self, &mut self or self?
//!
//! **Fix it: this file does not compile yet**
//!
//! The method bodies are right, but the receivers are wrong. Choose the *least powerful*
//! receiver that works for each. `close` must make further use of the account impossible.
//!
//! ## Hints
//!
//! 1. For each method: does it read, modify, or consume?
//! 2. How do you make the compiler reject any use after `close`?
//!
//! Check: `cargo ex 7 3`   Run `main`: `cargo ex run 7 3`

struct Account {
    owner: String,
    balance: i64,
}

impl Account {
    fn balance(self) -> i64 {
        self.balance
    }

    fn deposit(&self, amount: i64) {
        self.balance += amount;
    }

    /// Closes the account, returning the owner and the payout.
    fn close(&self) -> (String, i64) {
        (self.owner, self.balance)
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn life_of_an_account() {
        let mut a = Account {
            owner: "Ida".into(),
            balance: 0,
        };
        a.deposit(50);
        assert_eq!(a.balance(), 50);
        a.deposit(5);
        assert_eq!(a.close(), ("Ida".into(), 55));
    }
}
