//! # 4.11: Consuming a recursive structure
//!
//! **Implement: replace each `todo!()`**
//!
//! Flatten an owned binary tree into a vector in order (left, value, right), moving each
//! `String` out of the tree.
//!
//! ## Hints
//!
//! 1. Because you own the `Box`, you can move its contents out by dereferencing it.
//! 2. A helper that pushes into a `&mut Vec` avoids building a vector per node.
//!
//! Check: `cargo ex 4 11`   Run `main`: `cargo ex run 4 11`

struct Node {
    value: String,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

fn into_sorted(root: Option<Box<Node>>) -> Vec<String> {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(value: &str, left: Option<Box<Node>>, right: Option<Box<Node>>) -> Option<Box<Node>> {
        Some(Box::new(Node {
            value: value.into(),
            left,
            right,
        }))
    }
    #[test]
    fn flattens() {
        let tree = node(
            "d",
            node("b", node("a", None, None), node("c", None, None)),
            node("e", None, None),
        );
        assert_eq!(into_sorted(tree), ["a", "b", "c", "d", "e"]);
        assert!(into_sorted(None).is_empty());
    }
}
