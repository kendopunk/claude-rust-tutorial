//! # Answer 15.12: When a thread panics
//!
//! ## Why
//!
//! A panic stays inside its thread and arrives as a payload in `join`. A mutex is poisoned if a
//! thread panics while holding the lock, warning that the data may be inconsistent.
//! `into_inner` on the error is how you say "I know, go ahead".

use std::sync::Mutex;
use std::thread;

fn run(jobs: Vec<fn() -> i32>) -> Vec<Result<i32, String>> {
    let handles: Vec<_> = jobs.into_iter().map(thread::spawn).collect();
    handles
        .into_iter()
        .map(|h| {
            h.join().map_err(|payload| {
                if let Some(s) = payload.downcast_ref::<&str>() {
                    s.to_string()
                } else if let Some(s) = payload.downcast_ref::<String>() {
                    s.clone()
                } else {
                    "unknown panic".to_string()
                }
            })
        })
        .collect()
}

fn read_anyway(m: &Mutex<i32>) -> i32 {
    *m.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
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
