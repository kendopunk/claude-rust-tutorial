//! # 17.9: Structured data hiding in the page
//!
//! **Implement: replace each `todo!()`**
//!
//! Many pages embed machine-readable data in `<script type="application/ld+json">`. Find the
//! first block that describes a `Product` and deserialize it. Skip invalid blocks and those of
//! other types.
//!
//! ## Hints
//!
//! 1. Look for structured data before you scrape the visible HTML.
//! 2. `#[serde(rename = "...")]` maps names such as `@type`. A nested object needs its own
//!    struct.
//!
//! Check: `cargo ex 17 9`   Run `main`: `cargo ex run 17 9`

use scraper::{Html, Selector};
use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq)]
struct Offer {
    price: f64,
    // The JSON name is `priceCurrency`.
    currency: String,
}

#[derive(Debug, Deserialize, PartialEq)]
struct Product {
    // The JSON name is `@type`.
    kind: String,
    name: String,
    offers: Offer,
}

fn product(html: &str) -> Option<Product> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_product() {
        let html = r#"
            <script type="application/ld+json">{"@type": "Organization", "name": "Shop"}</script>
            <script type="application/ld+json">{broken</script>
            <script type="application/ld+json">
              {"@type": "Product", "name": "Lamp", "sku": 7, "offers": {"price": 9.5, "priceCurrency": "EUR"}}
            </script>"#;
        let p = product(html).unwrap();
        assert_eq!(
            (p.name.as_str(), p.offers),
            (
                "Lamp",
                Offer {
                    price: 9.5,
                    currency: "EUR".into()
                }
            )
        );
        assert_eq!(product("<p>nothing</p>"), None);
    }
}
