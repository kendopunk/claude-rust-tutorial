//! # 5.15: Two elements, both mutable
//!
//! **Implement: replace each `todo!()`**
//!
//! Move `amount` from one account to another. Return an error message and change nothing if the
//! indices are equal or out of range (`"bad accounts"`), or if the money isn't there
//! (`"insufficient funds"`).
//!
//! ## Hints
//!
//! 1. `slice::get_disjoint_mut` takes an array of indices and checks them for you.
//! 2. An array pattern can destructure its result.
//!
//! Check: `cargo ex 5 15`   Run `main`: `cargo ex run 5 15`

#[derive(Debug, PartialEq)]
struct Account {
    balance: u64,
}

fn transfer(
    accounts: &mut [Account],
    from: usize,
    to: usize,
    amount: u64,
) -> Result<(), &'static str> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn accounts() -> [Account; 2] {
        [Account { balance: 100 }, Account { balance: 5 }]
    }
    #[test]
    fn transfers() {
        let mut a = accounts();
        assert_eq!(transfer(&mut a, 0, 1, 30), Ok(()));
        assert_eq!((a[0].balance, a[1].balance), (70, 35));
    }
    #[test]
    fn refuses() {
        let mut a = accounts();
        assert_eq!(transfer(&mut a, 0, 0, 1), Err("bad accounts"));
        assert_eq!(transfer(&mut a, 0, 7, 1), Err("bad accounts"));
        assert_eq!(transfer(&mut a, 1, 0, 6), Err("insufficient funds"));
        assert_eq!(a, accounts());
    }
}
