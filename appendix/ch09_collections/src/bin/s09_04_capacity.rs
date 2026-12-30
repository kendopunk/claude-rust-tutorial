//! # Answer 9.4: Length and capacity
//!
//! ## Why
//!
//! `with_capacity` reserves without creating elements, so len is 0. `resize` creates elements.
//! `truncate` and `clear` drop elements but keep the allocation, which makes them ideal for
//! reusing a buffer in a loop. Only `shrink_to_fit` gives memory back.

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

const ANSWER: [(usize, bool); 5] = [(0, true), (4, true), (4, true), (0, true), (1, false)];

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
