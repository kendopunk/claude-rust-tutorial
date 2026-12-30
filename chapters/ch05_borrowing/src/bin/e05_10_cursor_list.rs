//! # 5.10: Walking a list with &mut
//!
//! **Implement: replace each `todo!()`**
//!
//! Append a value to the end of a singly linked list, iteratively.
//!
//! ## Hints
//!
//! 1. Keep a cursor of type `&mut Option<Box<Node>>` that advances to the next link.
//! 2. Loop while the link it points to is occupied, then write to the empty one.
//!
//! Check: `cargo ex 5 10`   Run `main`: `cargo ex run 5 10`

#[derive(Default)]
struct List {
    head: Option<Box<Node>>,
}

struct Node {
    value: i32,
    next: Option<Box<Node>>,
}

impl List {
    fn push_back(&mut self, value: i32) {
        todo!()
    }

    fn to_vec(&self) -> Vec<i32> {
        let mut out = vec![];
        let mut cursor = &self.head;
        while let Some(node) = cursor {
            out.push(node.value);
            cursor = &node.next;
        }
        out
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appends() {
        let mut l = List::default();
        for i in 1..=3 {
            l.push_back(i);
        }
        assert_eq!(l.to_vec(), [1, 2, 3]);
    }
}
