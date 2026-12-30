//! # 15.11: Avoiding deadlock
//!
//! **Implement: replace each `todo!()`**
//!
//! Transfer money between two accounts that have separate locks. Opposite transfers running at
//! the same time must not deadlock. Return `false`, changing nothing, if the money is
//! insufficient. A transfer to the same account succeeds without doing anything, if the balance
//! covers it.
//!
//! ## Hints
//!
//! 1. Deadlock needs two threads that take the same locks in different orders. The ids give you
//!    an order.
//! 2. What happens if you lock the same mutex twice on one thread?
//!
//! Check: `cargo ex 15 11`   Run `main`: `cargo ex run 15 11`

use std::sync::Mutex;

struct Account {
    id: u32,
    balance: Mutex<u64>,
}

fn transfer(from: &Account, to: &Account, amount: u64) -> bool {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::sync::{Arc, mpsc};
    fn account(id: u32, balance: u64) -> Account {
        Account {
            id,
            balance: Mutex::new(balance),
        }
    }
    #[test]
    fn basics() {
        let (a, b) = (account(1, 10), account(2, 0));
        assert!(transfer(&a, &b, 4));
        assert!(!transfer(&a, &b, 7));
        assert_eq!(
            (*a.balance.lock().unwrap(), *b.balance.lock().unwrap()),
            (6, 4)
        );
    }
    fn within_5s(work: impl FnOnce() + Send + 'static) {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            work();
            tx.send(()).unwrap();
        });
        rx.recv_timeout(std::time::Duration::from_secs(5))
            .expect("panicked or deadlocked");
    }
    #[test]
    fn same_account() {
        within_5s(|| {
            let a = account(1, 10);
            assert!(transfer(&a, &a, 10));
            assert!(!transfer(&a, &a, 11));
            assert_eq!(*a.balance.lock().unwrap(), 10);
        });
    }
    #[test]
    fn no_deadlock() {
        within_5s(|| {
            let (a, b) = (account(1, 1000), account(2, 1000));
            std::thread::scope(|s| {
                s.spawn(|| {
                    (0..20_000).for_each(|_| {
                        transfer(&a, &b, 1);
                    })
                });
                s.spawn(|| {
                    (0..20_000).for_each(|_| {
                        transfer(&b, &a, 1);
                    })
                });
            });
            assert_eq!(
                *a.balance.lock().unwrap() + *b.balance.lock().unwrap(),
                2000
            );
        });
    }
}
