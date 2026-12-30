//! # Answer 12.1: Calling a closure that mutates
//!
//! ## Why
//!
//! A closure stores its captures like a struct, and an `FnMut` call takes `&mut self`. So the
//! binding must be `mut`, and `repeat` must require `FnMut` rather than `Fn`.

fn repeat(n: usize, mut f: impl FnMut()) {
    for _ in 0..n {
        f();
    }
}

fn count_calls() -> i32 {
    let mut count = 0;
    let mut bump = || count += 1;
    bump();
    repeat(4, bump);
    count
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        assert_eq!(count_calls(), 5);
    }
}
