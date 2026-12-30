//! # Answer 15.13: A small thread pool
//!
//! ## Why
//!
//! With `while let` the lock guard, a temporary, would live through the body, so only one job
//! could run at a time. `let job = ...;` releases it first. Taking the `Sender` out in `drop`
//! closes the channel; `recv` still delivers what's queued and then errors.

use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};

type Job = Box<dyn FnOnce() + Send>;

struct Pool {
    jobs: Option<mpsc::Sender<Job>>,
    workers: Vec<JoinHandle<()>>,
}

impl Pool {
    fn new(size: usize) -> Self {
        let (tx, rx) = mpsc::channel::<Job>();
        let rx = Arc::new(Mutex::new(rx));
        let workers = (0..size)
            .map(|_| {
                let rx = Arc::clone(&rx);
                thread::spawn(move || {
                    loop {
                        let job = rx.lock().unwrap().recv();
                        match job {
                            Ok(job) => job(),
                            Err(_) => break,
                        }
                    }
                })
            })
            .collect();
        Pool {
            jobs: Some(tx),
            workers,
        }
    }

    fn run(&self, job: impl FnOnce() + Send + 'static) {
        let jobs = self.jobs.as_ref().expect("only taken in drop");
        jobs.send(Box::new(job)).expect("workers are running");
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        drop(self.jobs.take());
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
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
