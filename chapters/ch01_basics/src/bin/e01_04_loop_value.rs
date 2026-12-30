//! # 1.4: loop as an expression
//!
//! **Implement: replace each `todo!()`**
//!
//! Return the first power of `base` that is strictly greater than `limit`, starting from `base`
//! to the power 0. Use `loop`, and get the result out of it without a variable declared outside
//! the loop just to hold the answer. Assume `base >= 2`.
//!
//! ## Hints
//!
//! 1. `loop` is the only loop that can evaluate to something other than `()`.
//! 2. Why can't `while` do the same? Consider what it would evaluate to if the condition were
//!    false at once.
//!
//! Check: `cargo ex 1 4`   Run `main`: `cargo ex run 1 4`

fn first_power_above(base: u64, limit: u64) -> u64 {
    let mut exp = 0;

    let result = loop {
        while base.pow(exp) <= limit {
            exp += 1;
            continue;
        }
        break base.pow(exp);
    };

    result
}

fn main() {
    // Scratch space: call your code from here and print things.
    let r1 = first_power_above(3, 14);
    dbg!(r1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn powers() {
        assert_eq!(first_power_above(2, 1000), 1024);
        assert_eq!(first_power_above(3, 81), 243);
        assert_eq!(first_power_above(10, 0), 1);
    }
}
