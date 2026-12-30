//! # 15.13: A small thread pool
//!
//! **Implement: replace each `todo!()`**
//!
//! A fixed number of workers take jobs from a shared queue. Dropping the pool must finish all
//! queued jobs and wait for the workers.
//!
//! ## Hints
//!
//! 1. An mpsc `Receiver` can't be cloned, so share it behind a lock.
//! 2. In `while let Ok(job) = rx.lock().unwrap().recv()`, how long does the guard live?
//! 3. To end the workers, close the channel *before* joining. An `Option<Sender>` lets you do
//!    that in `drop`.
//!
//! Check: `cargo ex 15 13`   Run `main`: `cargo ex run 15 13`

use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};

type Job = Box<dyn FnOnce() + Send>;

struct Pool {
    jobs: Option<mpsc::Sender<Job>>,
    workers: Vec<JoinHandle<()>>,
}

impl Pool {
    fn new(size: usize) -> Self {
        todo!()
    }

    fn run(&self, job: impl FnOnce() + Send + 'static) {
        todo!()
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        todo!()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::sync::Barrier;
    use std::sync::atomic::{AtomicUsize, Ordering};
    #[test]
    fn finishes_queued_jobs() {
        let done = Arc::new(AtomicUsize::new(0));
        let pool = Pool::new(3);
        for _ in 0..50 {
            let done = Arc::clone(&done);
            pool.run(move || {
                done.fetch_add(1, Ordering::Relaxed);
            });
        }
        drop(pool);
        assert_eq!(done.load(Ordering::Relaxed), 50);
    }
    #[test]
    fn jobs_overlap() {
        // Each job waits for the other, so this only works if two run at once.
        let (tx, rx) = mpsc::channel();
        let barrier = Arc::new(Barrier::new(2));
        let pool = Pool::new(2);
        for _ in 0..2 {
            let (barrier, tx) = (Arc::clone(&barrier), tx.clone());
            pool.run(move || {
                barrier.wait();
                tx.send(()).unwrap();
            });
        }
        let ok = (0..2).all(|_| rx.recv_timeout(std::time::Duration::from_secs(5)).is_ok());
        if !ok {
            std::mem::forget(pool); // dropping it would hang
            panic!("jobs don't run in parallel");
        }
    }
}
