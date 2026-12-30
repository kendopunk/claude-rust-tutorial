//! # 12.12: Passing a closure through recursion
//!
//! **Implement: replace each `todo!()`**
//!
//! Call `visit` with each node's name and depth, parents before children. The closure must be
//! passed down through the recursion.
//!
//! ## Hints
//!
//! 1. With `impl FnMut`, each recursion level would wrap it in another `&mut`, creating
//!    infinitely many types.
//! 2. What parameter type stays the same at every level?
//!
//! Check: `cargo ex 12 12`   Run `main`: `cargo ex run 12 12`

struct Tree {
    name: &'static str,
    children: Vec<Tree>,
}

fn walk(tree: &Tree, depth: usize, visit: &mut dyn FnMut(&str, usize)) {
    todo!()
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
