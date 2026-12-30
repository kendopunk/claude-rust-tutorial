//! # Answer 3.11: Same name, new type
//!
//! ## Why
//!
//! A variable's type is fixed for life; shadowing creates a new variable that may have another
//! type. It's idiomatic for "same thing, further processed" pipelines, and it also prevents
//! accidental use of the stale, unprocessed value.

/// Averages comma-separated numbers; anything unparsable is ignored.
fn average(input: &str) -> Option<f64> {
    let input = input.trim();
    let input = input
        .split(',')
        .filter_map(|n| n.trim().parse().ok())
        .collect::<Vec<f64>>();
    if input.is_empty() {
        return None;
    }
    Some(input.iter().sum::<f64>() / input.len() as f64)
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn averages() {
        assert_eq!(average(" 1, 2, x, 6 "), Some(3.0));
        assert_eq!(average("  "), None);
    }
}
