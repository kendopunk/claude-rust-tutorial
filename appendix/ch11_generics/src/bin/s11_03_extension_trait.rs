//! # Answer 11.3: Adding methods to foreign types
//!
//! ## Why
//!
//! The orphan rule requires that either the trait or the type is local. Extension traits use
//! the first option, and callers must import the trait to see its methods.

trait Mean {
    fn mean(&self) -> Option<f64>;
}

trait Truncated {
    fn truncated(&self, max: usize) -> String;
}

impl Mean for [f64] {
    fn mean(&self) -> Option<f64> {
        (!self.is_empty()).then(|| self.iter().sum::<f64>() / self.len() as f64)
    }
}

impl Truncated for str {
    fn truncated(&self, max: usize) -> String {
        match self.char_indices().nth(max) {
            Some((end, _)) => format!("{}…", &self[..end]),
            None => self.to_string(),
        }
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
