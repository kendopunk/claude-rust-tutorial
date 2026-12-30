//! # Answer 8.15: What type did I just bind?
//!
//! ## Why
//!
//! Default binding modes: matching `&Item::Weighted { .. }` without writing `&` makes every
//! binding a reference. Numbers are dereferenced with `*`. The string must be cloned, since we
//! only borrowed the item.

enum Item {
    Single(String),
    Weighted { name: String, grams: u32 },
}

fn summarize(item: &Item) -> (String, u32) {
    match item {
        Item::Single(name) => (name.clone(), 1),
        Item::Weighted { name, grams } => (name.clone(), *grams),
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarizes() {
        assert_eq!(summarize(&Item::Single("egg".into())), ("egg".into(), 1));
        assert_eq!(
            summarize(&Item::Weighted {
                name: "rice".into(),
                grams: 500
            }),
            ("rice".into(), 500)
        );
    }
}
