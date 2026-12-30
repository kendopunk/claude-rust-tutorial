//! # Answer 5.15: Two elements, both mutable
//!
//! ## Why
//!
//! `get_disjoint_mut([a, b])` returns `Err` if indices overlap or are out of bounds; otherwise
//! you get one `&mut` per index. Before it was stabilized (1.86) you would have used
//! `split_at_mut` with some index arithmetic.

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
    let Ok([from, to]) = accounts.get_disjoint_mut([from, to]) else {
        return Err("bad accounts");
    };
    from.balance = from
        .balance
        .checked_sub(amount)
        .ok_or("insufficient funds")?;
    to.balance += amount;
    Ok(())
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
