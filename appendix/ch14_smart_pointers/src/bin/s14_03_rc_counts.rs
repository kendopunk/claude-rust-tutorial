//! # Answer 14.3: Counting owners
//!
//! ## Why
//!
//! 1: just `a`, (1, 0). 2: `a`, `b` and `c`, (3, 0). 3: `c` has been dropped and a weak
//! reference was added, (2, 1). 4: `drop(b)` leaves (1, 1). The value is dropped when strong
//! hits 0, and the allocation is freed when weak does as well.

use std::rc::Rc;

fn counts() -> [(usize, usize); 4] {
    let count = |rc: &Rc<i32>| (Rc::strong_count(rc), Rc::weak_count(rc));
    let a = Rc::new(5);
    let one = count(&a);
    let b = Rc::clone(&a);
    let two = {
        let c = b.clone();
        count(&c)
    };
    let weak = Rc::downgrade(&b);
    let three = count(&a);
    drop(b);
    let four = count(&a);
    [one, two, three, four]
}

const ANSWER: [(usize, usize); 4] = [(1, 0), (3, 0), (2, 1), (1, 1)];

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prediction() {
        for (i, (actual, guess)) in counts().iter().zip(ANSWER).enumerate() {
            assert!(*actual == guess, "point {} is wrong", i + 1);
        }
    }
}
