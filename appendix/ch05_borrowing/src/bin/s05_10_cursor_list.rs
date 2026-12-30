//! # Answer 5.10: Walking a list with &mut
//!
//! ## Why
//!
//! The cursor points at a *link*, not a node, so the final empty link can be overwritten and an
//! empty list needs no special case. Each step replaces `cursor` with a reborrow from deeper in
//! the list.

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
        let mut cursor = &mut self.head;
        while let Some(node) = cursor {
            cursor = &mut node.next;
        }
        *cursor = Some(Box::new(Node { value, next: None }));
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
