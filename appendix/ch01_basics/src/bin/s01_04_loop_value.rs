//! # Answer 1.4: loop as an expression
//!
//! ## Why
//!
//! `break value` makes `loop` an expression. `while` and `for` may finish without reaching a
//! `break`, so they have no value to give and always evaluate to `()`.

fn first_power_above(base: u64, limit: u64) -> u64 {
    let mut power = 1;
    loop {
        if power > limit {
            break power;
        }
        power *= base;
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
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
