//! # Answer 14.5: Rc<RefCell<T>>
//!
//! ## Why
//!
//! `Rc::clone(&account)` creates another owner of the same `RefCell`. Holding a single
//! `borrow_mut` guard covers both the check and the update. The thread-safe counterpart is
//! `Arc<Mutex<T>>`.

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
        Card {
            account: Rc::clone(account),
        }
    }

    /// Returns whether the payment went through.
    fn pay(&self, amount: u32) -> bool {
        let mut account = self.account.borrow_mut();
        match account.balance.checked_sub(amount) {
            Some(rest) => {
                account.balance = rest;
                true
            }
            None => false,
        }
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
