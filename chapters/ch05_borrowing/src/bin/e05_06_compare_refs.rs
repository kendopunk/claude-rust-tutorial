//! # 5.6: Comparing references
//!
//! **Predict: fill in the answers *before* running anything**
//!
//! What does `==` compare when both sides are references? Predict each result.
//!
//! ## Hints
//!
//! 1. `PartialEq` for `&A` is defined in terms of `PartialEq` for `A`.
//! 2. `std::ptr::eq` asks a different question.
//!
//! Check: `cargo ex 5 6`   Run `main`: `cargo ex run 5 6`

/// [ &a == &b, ptr::eq(&a, &b), r1 == r2, ptr::eq(r1, r2), &&a == &&b ]
fn compare() -> [bool; 5] {
    let a = String::from("same");
    let b = String::from("same");
    let r1 = &a;
    let r2 = r1;
    [
        &a == &b,
        std::ptr::eq(&a, &b),
        r1 == r2,
        std::ptr::eq(r1, r2),
        &&a == &&b,
    ]
}

const ANSWER: Option<[bool; 5]> = None; // e.g. Some([true, true, true, true, true])

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prediction() {
        assert!(Some(compare()) == ANSWER, "not quite");
    }
}
