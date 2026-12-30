//! # Answer 7.3: &self, &mut self or self?
//!
//! ## Why
//!
//! Read: `&self`. Modify: `&mut self`. Consume: `self`. Taking `self` by value moves the
//! account into `close`, so calling anything on it later is a compile error. That's a guarantee
//! no run-time flag gives.

struct Account {
    owner: String,
    balance: i64,
}

impl Account {
    fn balance(&self) -> i64 {
        self.balance
    }

    fn deposit(&mut self, amount: i64) {
        self.balance += amount;
    }

    /// Closes the account, returning the owner and the payout.
    fn close(self) -> (String, i64) {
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
