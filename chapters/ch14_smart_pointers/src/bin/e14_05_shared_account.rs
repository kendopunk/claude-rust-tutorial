//! # 14.5: Rc<RefCell<T>>
//!
//! **Implement: replace each `todo!()`**
//!
//! Two cards draw on one account. Implement `Card::new`, sharing the account, and `Card::pay`,
//! which refuses payments that would overdraw it.
//!
//! ## Hints
//!
//! 1. `Rc` gives shared ownership, and `RefCell` gives mutation through it.
//! 2. Borrow once and keep the guard in a variable, or borrow for each access?
//!
//! Check: `cargo ex 14 5`   Run `main`: `cargo ex run 14 5`

use std::cell::RefCell;
use std::rc::Rc;

struct Account {
    balance: u32,
}

struct Card {
    account: Rc<RefCell<Account>>,
}

impl Card {
    fn new(account: &Rc<RefCell<Account>>) -> Self {
        todo!()
    }

    /// Returns whether the payment went through.
    fn pay(&self, amount: u32) -> bool {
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
    fn shares_the_balance() {
        let account = Rc::new(RefCell::new(Account { balance: 100 }));
        let (a, b) = (Card::new(&account), Card::new(&account));
        assert!(a.pay(70));
        assert!(!b.pay(31));
        assert!(b.pay(30));
        assert_eq!(account.borrow().balance, 0);
        assert_eq!(Rc::strong_count(&account), 3);
    }
}
