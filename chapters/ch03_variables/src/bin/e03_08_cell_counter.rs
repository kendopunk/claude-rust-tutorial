//! # 3.8: Mutation behind a shared reference
//!
//! **Implement: replace each `todo!()`**
//!
//! `Page::view` takes `&self`, yet has to count views. Implement both methods. The field type
//! is already chosen for you.
//!
//! ## Hints
//!
//! 1. `Cell<T>` never hands out a reference to its contents. How do you read and replace the
//!    value?
//!
//! Check: `cargo ex 3 8`   Run `main`: `cargo ex run 3 8`

use std::cell::Cell;

struct Page {
    title: String,
    views: Cell<u32>,
}

impl Page {
    /// Counts the view and returns the title.
    fn view(&self) -> &str {
        todo!()
    }

    fn views(&self) -> u32 {
        todo!()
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
