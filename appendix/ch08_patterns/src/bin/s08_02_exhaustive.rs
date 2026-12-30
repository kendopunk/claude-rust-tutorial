//! # Answer 8.2: Covering every case
//!
//! ## Why
//!
//! Listing all the variants means a future `Day` variant causes a compile error here instead of
//! a wrong answer. For integers, listing every value is impractical, so an open range or `_` is
//! reasonable.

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
        Day::Mon | Day::Tue | Day::Wed | Day::Thu | Day::Fri => false,
    }
}

fn grade(score: u8) -> char {
    match score {
        90..=100 => 'A',
        70..=89 => 'B',
        0..=69 => 'C',
        101.. => '?',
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
