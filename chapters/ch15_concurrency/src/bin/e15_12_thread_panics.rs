//! # 15.12: When a thread panics
//!
//! **Implement: replace each `todo!()`**
//!
//! Run each job on its own thread. Return its result, or the panic message as the error. (The
//! panic output in the terminal is expected.) Then implement `read_anyway`, which reads a mutex
//! even if it's been poisoned.
//!
//! ## Hints
//!
//! 1. `join` returns `Result<T, Box<dyn Any + Send>>`.
//! 2. The payload of `panic!("literal")` is a `&'static str`, and with formatting it's a
//!    `String`.
//! 3. `PoisonError` still gives you access to the guard.
//!
//! Check: `cargo ex 15 12`   Run `main`: `cargo ex run 15 12`

use std::sync::Mutex;
use std::thread;

fn run(jobs: Vec<fn() -> i32>) -> Vec<Result<i32, String>> {
    todo!()
}

fn read_anyway(m: &Mutex<i32>) -> i32 {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_panics() {
        let n = || -> i32 { panic!("code {}", std::hint::black_box(7)) };
        assert_eq!(
            run(vec![|| 1, || panic!("boom"), n]),
            [Ok(1), Err("boom".into()), Err("code 7".into())]
        );
    }
    #[test]
    fn reads_poisoned() {
        let m = Mutex::new(5);
        thread::scope(|s| {
            let _ = s
                .spawn(|| {
                    let _guard = m.lock().unwrap();
                    panic!("poisoning on purpose");
                })
                .join();
        });
        assert!(m.is_poisoned());
        assert_eq!(read_anyway(&m), 5);
    }
}
