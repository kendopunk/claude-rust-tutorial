//! # Answer 12.12: Passing a closure through recursion
//!
//! ## Why
//!
//! `&mut dyn FnMut(..)` is a single type, however deep the recursion. With a generic `F`,
//! recursive calls passing `&mut visit` would instantiate `F`, `&mut F`, `&mut &mut F` ... and
//! hit the recursion limit. Taking `&mut F` generically works too.

struct Tree {
    name: &'static str,
    children: Vec<Tree>,
}

fn walk(tree: &Tree, depth: usize, visit: &mut dyn FnMut(&str, usize)) {
    visit(tree.name, depth);
    for child in &tree.children {
        walk(child, depth + 1, visit);
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> Tree {
        let leaf = |name| Tree {
            name,
            children: vec![],
        };
        Tree {
            name: "root",
            children: vec![
                Tree {
                    name: "a",
                    children: vec![leaf("a1")],
                },
                leaf("b"),
            ],
        }
    }
    #[test]
    fn visits_in_order() {
        let mut out = vec![];
        walk(&tree(), 0, &mut |name, depth| {
            out.push(format!("{}{name}", "-".repeat(depth)))
        });
        assert_eq!(out, ["root", "-a", "--a1", "-b"]);
    }
}
