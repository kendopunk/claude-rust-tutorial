//! # 11.3: Adding methods to foreign types
//!
//! **Implement: replace each `todo!()`**
//!
//! Add `mean()` to every slice of `f64`, and `truncated(max)` to `str`, which shortens to `max`
//! characters and adds `'…'` only if something was cut.
//!
//! ## Hints
//!
//! 1. You may implement *your* trait for a foreign type. What would the orphan rule forbid?
//! 2. Implement on `[f64]` and `str`; `Vec<f64>` and `String` reach them via auto-deref.
//!
//! Check: `cargo ex 11 3`   Run `main`: `cargo ex run 11 3`

trait Mean {
    fn mean(&self) -> Option<f64>;
}

trait Truncated {
    fn truncated(&self, max: usize) -> String;
}

impl Mean for [f64] {
    fn mean(&self) -> Option<f64> {
        todo!()
    }
}

impl Truncated for str {
    fn truncated(&self, max: usize) -> String {
        todo!()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn means() {
        assert_eq!(vec![1.0, 2.0, 6.0].mean(), Some(3.0));
        assert_eq!([].mean(), None);
    }
    #[test]
    fn truncates() {
        assert_eq!("añejo".truncated(2), "añ…");
        assert_eq!(String::from("abc").truncated(3), "abc");
    }
}
