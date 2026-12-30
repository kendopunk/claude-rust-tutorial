//! # Answer 9.5: Splitting a vector in place
//!
//! ## Why
//!
//! `extract_if(range, pred)` (stable since 1.87) removes and yields matching elements lazily,
//! so you must consume the iterator. `drain(..n)` shifts the rest down once, in O(len).

#[derive(Debug, Clone, PartialEq)]
struct Order {
    id: u32,
    total: u32,
}

fn remove_empty(orders: &mut Vec<Order>) -> Vec<Order> {
    orders.extract_if(.., |o| o.total == 0).collect()
}

fn take_front(orders: &mut Vec<Order>, n: usize) -> Vec<Order> {
    let n = n.min(orders.len());
    orders.drain(..n).collect()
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
