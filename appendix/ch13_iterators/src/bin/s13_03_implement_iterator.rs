//! # Answer 13.3: Implementing Iterator
//!
//! ## Why
//!
//! Keeping `next` and `after` as `Option`s lets an overflow travel through the state: the value
//! before it is still yielded, then `?` ends the iteration. All the other iterator methods come
//! free.

struct Fib {
    current: Option<u32>,
    following: Option<u32>,
}

impl Fib {
    fn new() -> Self {
        Fib {
            current: Some(0),
            following: Some(1),
        }
    }
}

impl Iterator for Fib {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        let value = self.current?;
        self.current = self.following;
        self.following = self.following.and_then(|f| f.checked_add(value));
        Some(value)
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
