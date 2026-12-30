//! # Answer 14.9: A stack made of boxes
//!
//! ## Why
//!
//! `take` does all the ownership shuffling without `unsafe`. In `drop`, taking each `next`
//! before the node dies means every node is dropped with an empty tail, using constant stack
//! space.

struct Node<T> {
    value: T,
    next: Option<Box<Node<T>>>,
}

struct Stack<T> {
    head: Option<Box<Node<T>>>,
}

impl<T> Stack<T> {
    fn new() -> Self {
        Stack { head: None }
    }

    fn push(&mut self, value: T) {
        let next = self.head.take();
        self.head = Some(Box::new(Node { value, next }));
    }

    fn pop(&mut self) -> Option<T> {
        let node = self.head.take()?;
        self.head = node.next;
        Some(node.value)
    }

    fn peek_mut(&mut self) -> Option<&mut T> {
        self.head.as_mut().map(|node| &mut node.value)
    }
}

impl<T> Drop for Stack<T> {
    fn drop(&mut self) {
        let mut next = self.head.take();
        while let Some(mut node) = next {
            next = node.next.take();
        }
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_in_first_out() {
        let mut s = Stack::new();
        s.push(1);
        s.push(2);
        *s.peek_mut().unwrap() *= 10;
        assert_eq!((s.pop(), s.pop(), s.pop()), (Some(20), Some(1), None));
        assert!(s.peek_mut().is_none());
    }
    #[test]
    fn long_lists_drop_safely() {
        let mut s = Stack::new();
        for i in 0..200_000 {
            s.push(i);
        }
        drop(s);
    }
}
