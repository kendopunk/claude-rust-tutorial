//! # Answer 13.14: Generating sequences
//!
//! ## Why
//!
//! `successors` suits sequences in which each item follows from the last, and `from_fn` suits
//! anything with hidden state. An empty chunk signals that the source has run dry.

/// Assume `n >= 1`.
fn collatz(n: u64) -> impl Iterator<Item = u64> {
    std::iter::successors(Some(n), |&x| match x {
        1 => None,
        x if x % 2 == 0 => Some(x / 2),
        x => Some(3 * x + 1),
    })
}

/// Assume `size > 0`.
fn chunks_of<T>(mut items: impl Iterator<Item = T>, size: usize) -> impl Iterator<Item = Vec<T>> {
    std::iter::from_fn(move || {
        let chunk: Vec<T> = items.by_ref().take(size).collect();
        (!chunk.is_empty()).then_some(chunk)
    })
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sequence() {
        assert_eq!(
            collatz(6).collect::<Vec<_>>(),
            [6, 3, 10, 5, 16, 8, 4, 2, 1]
        );
        assert_eq!(collatz(1).count(), 1);
    }
    #[test]
    fn chunks() {
        assert_eq!(
            chunks_of(1..=5, 2).collect::<Vec<_>>(),
            [vec![1, 2], vec![3, 4], vec![5]]
        );
        assert_eq!(chunks_of("".chars(), 2).count(), 0);
    }
}
