//! # 8.2: Covering every case
//!
//! **Fix it: this file does not compile yet**
//!
//! Two matches aren't exhaustive. Weekend days are `Sat` and `Sun`. Fix `is_weekend` *without*
//! a wildcard, and `grade` by covering what's missing: scores over 100 give `'?'`.
//!
//! ## Hints
//!
//! 1. Or-patterns, `A | B`, keep an exhaustive match compact.
//! 2. The compiler checks integer ranges for gaps too; its message names the missing one.
//!
//! Check: `cargo ex 8 2`   Run `main`: `cargo ex run 8 2`

enum Day {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

fn is_weekend(day: Day) -> bool {
    match day {
        Day::Sat | Day::Sun => true,
        Day::Mon | Day::Fri => false,
    }
}

fn grade(score: u8) -> char {
    match score {
        90..=100 => 'A',
        70..=89 => 'B',
        1..=69 => 'C',
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weekends() {
        assert!(is_weekend(Day::Sun));
        assert!(!is_weekend(Day::Wed));
    }
    #[test]
    fn grades() {
        assert_eq!(
            [0, 69, 70, 89, 90, 100, 101, 255].map(grade),
            ['C', 'C', 'B', 'B', 'A', 'A', '?', '?']
        );
    }
}
