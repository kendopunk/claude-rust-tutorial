//! # Answer 17.9: Structured data hiding in the page
//!
//! ## Why
//!
//! JSON-LD is far more stable than the page's markup. Unknown fields are ignored by default, so
//! the structs only need to mention what you use. Types that don't match fail to deserialize or
//! to pass the kind check, and both are skipped.

use scraper::{Html, Selector};
use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq)]
struct Offer {
    price: f64,
    #[serde(rename = "priceCurrency")]
    currency: String,
}

#[derive(Debug, Deserialize, PartialEq)]
struct Product {
    #[serde(rename = "@type")]
    kind: String,
    name: String,
    offers: Offer,
}

fn product(html: &str) -> Option<Product> {
    let page = Html::parse_document(html);
    let scripts = Selector::parse(r#"script[type="application/ld+json"]"#).expect("valid selector");
    page.select(&scripts)
        .filter_map(|s| serde_json::from_str::<Product>(&s.inner_html()).ok())
        .find(|p| p.kind == "Product")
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
