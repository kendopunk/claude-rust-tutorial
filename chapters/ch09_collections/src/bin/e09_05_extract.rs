//! # 9.5: Splitting a vector in place
//!
//! **Implement: replace each `todo!()`**
//!
//! Remove the orders with total 0 from `orders`, returning them. Keep the relative order of
//! both groups. Then implement `take_front`, which removes and returns up to `n` orders from
//! the front.
//!
//! ## Hints
//!
//! 1. `retain` discards what it removes. Look at `extract_if`, or partition after `mem::take`.
//! 2. `drain` takes a range, and panics if the range is too long.
//!
//! Check: `cargo ex 9 5`   Run `main`: `cargo ex run 9 5`

#[derive(Debug, Clone, PartialEq)]
struct Order {
    id: u32,
    total: u32,
}

fn remove_empty(orders: &mut Vec<Order>) -> Vec<Order> {
    todo!()
}

fn take_front(orders: &mut Vec<Order>, n: usize) -> Vec<Order> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn orders() -> Vec<Order> {
        [(1, 5), (2, 0), (3, 7), (4, 0)]
            .into_iter()
            .map(|(id, total)| Order { id, total })
            .collect()
    }
    fn ids(v: &[Order]) -> Vec<u32> {
        v.iter().map(|o| o.id).collect()
    }
    #[test]
    fn removes_empty() {
        let mut v = orders();
        assert_eq!(ids(&remove_empty(&mut v)), [2, 4]);
        assert_eq!(ids(&v), [1, 3]);
    }
    #[test]
    fn takes_front() {
        let mut v = orders();
        assert_eq!(ids(&take_front(&mut v, 3)), [1, 2, 3]);
        assert_eq!(ids(&take_front(&mut v, 3)), [4]);
        assert!(v.is_empty());
    }
}
