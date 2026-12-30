//! # 12.6: A closure that can run once
//!
//! **Fix it: this file does not compile yet**
//!
//! `make_report` passes a closure that gives away its captured string. Relax the bound on
//! `with_timing` to the weakest one that still works.
//!
//! ## Hints
//!
//! 1. Moving a captured value *out* of a closure can happen only one time.
//! 2. How often does `with_timing` call `f`?
//!
//! Check: `cargo ex 12 6`   Run `main`: `cargo ex run 12 6`

fn with_timing<T>(f: impl Fn() -> T) -> (T, std::time::Duration) {
    let start = std::time::Instant::now();
    let value = f();
    (value, start.elapsed())
}

fn make_report(title: String) -> String {
    let (report, _) = with_timing(|| {
        let mut text = title;
        text.push_str(": done");
        text
    });
    report
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports() {
        assert_eq!(make_report("job".into()), "job: done");
    }
}
