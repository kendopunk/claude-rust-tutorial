//! # Answer 17.4: Tables to structs
//!
//! ## Why
//!
//! Nested selection keeps cells grouped by row. A slice pattern checks the number of cells and
//! names them at once. Note that HTML parsers add a `<tbody>` even when the source has none.

use scraper::{Html, Selector};

#[derive(Debug, PartialEq)]
struct City {
    name: String,
    population: u32,
}

const PAGE: &str = "<table>
  <thead><tr><th>City</th><th>Population</th></tr></thead>
  <tbody>
    <tr><td>Oslo</td><td>717,710</td></tr>
    <tr><td colspan='2'>advertisement</td></tr>
    <tr><td>Atlantis</td><td>unknown</td></tr>
    <tr><td> Bergen </td><td> 291,940 </td></tr>
  </tbody></table>";

fn cities(html: &str) -> Vec<City> {
    let page = Html::parse_document(html);
    let rows = Selector::parse("tbody tr").expect("valid selector");
    let cells = Selector::parse("td").expect("valid selector");
    page.select(&rows)
        .filter_map(|row| {
            let texts: Vec<String> = row.select(&cells).map(|c| c.text().collect()).collect();
            let [name, population] = texts.as_slice() else {
                return None;
            };
            Some(City {
                name: name.trim().to_string(),
                population: population.trim().replace(',', "").parse().ok()?,
            })
        })
        .collect()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_table() {
        let city = |name: &str, population| City {
            name: name.into(),
            population,
        };
        assert_eq!(
            cities(PAGE),
            [city("Oslo", 717_710), city("Bergen", 291_940)]
        );
    }
}
