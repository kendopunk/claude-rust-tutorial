//! # Answer 17.2: Precise selectors
//!
//! ## Why
//!
//! `#products > li.product:not(.sold-out) .name` states the whole rule. Pushing the filtering
//! into the selector keeps the Rust code trivial, but anchor it to stable ids and classes
//! rather than to layout.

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
    let page = Html::parse_document(html);
    let names =
        Selector::parse("#products > li.product:not(.sold-out) .name").expect("valid selector");
    page.select(&names).map(|n| n.text().collect()).collect()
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
