//! # Answer 4.11: Consuming a recursive structure
//!
//! ## Why
//!
//! `Box` is special: `*boxed` can be moved out of, freeing the allocation. Owning the whole
//! node allows destructuring it into its three fields in one step.

struct Node {
    value: String,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

fn into_sorted(root: Option<Box<Node>>) -> Vec<String> {
    fn walk(node: Option<Box<Node>>, out: &mut Vec<String>) {
        if let Some(node) = node {
            let Node { value, left, right } = *node;
            walk(left, out);
            out.push(value);
            walk(right, out);
        }
    }
    let mut out = vec![];
    walk(root, &mut out);
    out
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
