//! # 17.4: Tables to structs
//!
//! **Implement: replace each `todo!()`**
//!
//! Turn each row of the table body into a `City`. Skip rows that don't fit (wrong number of
//! cells, or a population that isn't a number once the commas are removed).
//!
//! ## Hints
//!
//! 1. Select the rows, then select cells *within* each row: `ElementRef` has `select` as well.
//! 2. Collect the cell texts, then match on the slice.
//!
//! Check: `cargo ex 17 4`   Run `main`: `cargo ex run 17 4`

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
    todo!()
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
