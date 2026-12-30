//! # Answer 12.6: A closure that can run once
//!
//! ## Why
//!
//! A closure that moves a capture out implements only `FnOnce`. All closures implement
//! `FnOnce`, so it's the most permissive bound for the caller. If you call it once, ask for
//! `FnOnce`.

fn with_timing<T>(f: impl FnOnce() -> T) -> (T, std::time::Duration) {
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
