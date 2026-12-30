//! # 13.3: Implementing Iterator
//!
//! **Implement: replace each `todo!()`**
//!
//! Implement an iterator over the Fibonacci numbers (0, 1, 1, 2, ...) that ends before a `u32`
//! would overflow. The last value it yields is 2971215073.
//!
//! ## Hints
//!
//! 1. Only `next` is required. What state must be kept between calls?
//! 2. `checked_add` tells you when to stop. Make sure the last valid value still comes out.
//!
//! Check: `cargo ex 13 3`   Run `main`: `cargo ex run 13 3`

struct Fib {
    // Choose your state.
}

impl Fib {
    fn new() -> Self {
        todo!()
    }
}

impl Iterator for Fib {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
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
    fn starts_right() {
        assert_eq!(
            Fib::new().take(8).collect::<Vec<_>>(),
            [0, 1, 1, 2, 3, 5, 8, 13]
        );
    }
    #[test]
    fn stops_before_overflow() {
        assert_eq!(Fib::new().last(), Some(2971215073));
        assert_eq!(Fib::new().count(), 48);
    }
    #[test]
    fn free_methods() {
        assert_eq!(
            Fib::new()
                .take_while(|&x| x < 100)
                .filter(|x| x % 2 == 0)
                .sum::<u32>(),
            44
        );
    }
}
