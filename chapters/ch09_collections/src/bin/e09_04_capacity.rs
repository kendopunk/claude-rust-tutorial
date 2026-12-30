//! # 9.4: Length and capacity
//!
//! **Predict: fill in the answers *before* running anything**
//!
//! Predict the `len` after each step, and whether the buffer's capacity is still at least 10.
//!
//! ## Hints
//!
//! 1. Which operations destroy elements, and which release memory?
//! 2. `shrink_to_fit` is the only one here that is about capacity.
//!
//! Check: `cargo ex 9 4`   Run `main`: `cargo ex run 9 4`

fn steps() -> [(usize, bool); 5] {
    let mut v: Vec<u8> = Vec::with_capacity(10);
    let a = (v.len(), v.capacity() >= 10);
    v.resize(4, 7);
    let b = (v.len(), v.capacity() >= 10);
    v.truncate(9);
    let c = (v.len(), v.capacity() >= 10);
    v.clear();
    let d = (v.len(), v.capacity() >= 10);
    v.push(1);
    v.shrink_to_fit();
    let e = (v.len(), v.capacity() >= 10);
    [a, b, c, d, e]
}

const ANSWER: [(usize, bool); 5] = [(99, true); 5];

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prediction() {
        for (i, (actual, guess)) in steps().iter().zip(ANSWER).enumerate() {
            assert!(*actual == guess, "step {} is wrong", i + 1);
        }
    }
}
