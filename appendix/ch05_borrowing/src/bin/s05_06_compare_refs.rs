//! # Answer 5.6: Comparing references
//!
//! ## Why
//!
//! `==` on references compares the values behind them, at any depth, provided both sides have
//! the same number of `&`s. `ptr::eq` compares addresses: `a` and `b` are separate variables,
//! while `r1` and `r2` point to the same one.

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

const ANSWER: Option<[bool; 5]> = Some([true, false, true, true, true]);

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
