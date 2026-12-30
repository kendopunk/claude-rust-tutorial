//! # Answer 16.2: When does async code run?
//!
//! ## Why
//!
//! Creating `f` logs nothing, so "a" is first; awaiting it then logs "b". In `join!` the first
//! future runs up to its `yield_now` (c), then the second one does (d), then they're finished
//! in turn (e, f). Result: abcdef.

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

const ANSWER: &str = "abcdef";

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
