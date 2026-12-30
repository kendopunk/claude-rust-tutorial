//! # Answer 3.8: Mutation behind a shared reference
//!
//! ## Why
//!
//! `Cell` offers `get` (for `Copy` types) and `set`. Because no reference to the inside ever
//! exists, single-threaded mutation through `&self` is sound with no run-time check. `Cell`
//! isn't `Sync`, so the compiler stops you from sharing it across threads.

use std::cell::Cell;

struct Page {
    title: String,
    views: Cell<u32>,
}

impl Page {
    /// Counts the view and returns the title.
    fn view(&self) -> &str {
        self.views.set(self.views.get() + 1);
        &self.title
    }

    fn views(&self) -> u32 {
        self.views.get()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        let page = Page {
            title: "Home".into(),
            views: Cell::new(0),
        };
        let (a, b) = (&page, &page);
        assert_eq!(a.view(), "Home");
        assert_eq!(b.view(), "Home");
        assert_eq!(page.views(), 2);
    }
}
