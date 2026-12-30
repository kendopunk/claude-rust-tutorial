//! # Answer 15.11: Avoiding deadlock
//!
//! ## Why
//!
//! Always locking the lower id first makes a cycle of waiting threads impossible. The
//! same-account case needs special treatment, as `Mutex` isn't reentrant.

use std::sync::Mutex;

struct Account {
    id: u32,
    balance: Mutex<u64>,
}

fn transfer(from: &Account, to: &Account, amount: u64) -> bool {
    if from.id == to.id {
        return *from.balance.lock().unwrap() >= amount;
    }
    let (mut source, mut target);
    if from.id < to.id {
        source = from.balance.lock().unwrap();
        target = to.balance.lock().unwrap();
    } else {
        target = to.balance.lock().unwrap();
        source = from.balance.lock().unwrap();
    }
    if *source < amount {
        return false;
    }
    *source -= amount;
    *target += amount;
    true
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
