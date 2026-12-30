//! # 17.2: Precise selectors
//!
//! **Implement: replace each `todo!()`**
//!
//! Return the names of the products in the main list that aren't sold out. Let the selector do
//! all the filtering.
//!
//! ## Hints
//!
//! 1. `>` means direct child, and `:not(...)` excludes.
//! 2. Classes can be chained: `li.product`.
//!
//! Check: `cargo ex 17 2`   Run `main`: `cargo ex run 17 2`

use scraper::{Html, Selector};

const PAGE: &str = r#"
<ul id="products">
  <li class="product"><span class="name">Lamp</span></li>
  <li class="product sold-out"><span class="name">Desk</span></li>
  <li class="ad"><span class="name">Buy now!</span></li>
  <li class="product new"><span class="name">Chair</span></li>
</ul>
<ul id="related"><li class="product"><span class="name">Sofa</span></li></ul>"#;

fn available(html: &str) -> Vec<String> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_available() {
        assert_eq!(available(PAGE), ["Lamp", "Chair"]);
    }
}
