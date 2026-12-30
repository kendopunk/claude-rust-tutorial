//! # 14.3: Counting owners
//!
//! **Predict: fill in the answers *before* running anything**
//!
//! Predict the strong and weak counts at each of the numbered points.
//!
//! ## Hints
//!
//! 1. `Rc::clone` adds an owner. Leaving a scope removes one.
//! 2. `downgrade` doesn't create an owner.
//!
//! Check: `cargo ex 14 3`   Run `main`: `cargo ex run 14 3`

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

const ANSWER: [(usize, usize); 4] = [(0, 0); 4];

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
