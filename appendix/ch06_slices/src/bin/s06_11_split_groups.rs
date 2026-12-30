//! # Answer 6.11: Splitting on a separator
//!
//! ## Why
//!
//! `max_by_key` returns the *last* maximum, so we iterate in reverse to get the first. `split`
//! yields empty slices for adjacent zeros, which have to be filtered out. Results borrow from
//! the input.

fn best_group(values: &[u32]) -> Option<&[u32]> {
    values
        .split(|&v| v == 0)
        .filter(|group| !group.is_empty())
        .rev()
        .max_by_key(|group| group.iter().sum::<u32>())
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_best() {
        assert_eq!(best_group(&[1, 2, 0, 9, 0, 0, 4, 4]), Some(&[9][..]));
        assert_eq!(best_group(&[5, 0, 2, 3, 0]), Some(&[5][..]));
        assert_eq!(best_group(&[0, 0]), None);
        assert_eq!(best_group(&[]), None);
    }
}
