//! # 16.2: When does async code run?
//!
//! **Predict: fill in the answers *before* running anything**
//!
//! Predict the order in which the letters are logged.
//!
//! ## Hints
//!
//! 1. An `async` block does nothing until it's polled.
//! 2. `join!` polls its futures in turn, switching whenever one of them has to wait.
//!
//! Check: `cargo ex 16 2`   Run `main`: `cargo ex run 16 2`

use std::cell::RefCell;
use tokio::task::yield_now;

async fn scenario(log: &RefCell<String>) {
    let f = async { log.borrow_mut().push('b') };
    log.borrow_mut().push('a');
    f.await;
    tokio::join!(
        biased;
        async {
            log.borrow_mut().push('c');
            yield_now().await;
            log.borrow_mut().push('e');
        },
        async {
            log.borrow_mut().push('d');
            yield_now().await;
            log.borrow_mut().push('f');
        },
    );
}

const ANSWER: &str = "?";

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn prediction() {
        let log = RefCell::default();
        scenario(&log).await;
        assert!(
            *log.borrow() == ANSWER,
            "not quite: when is each future first polled?"
        );
    }
}
