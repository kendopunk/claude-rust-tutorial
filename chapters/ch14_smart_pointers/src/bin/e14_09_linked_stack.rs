//! # 14.9: A stack made of boxes
//!
//! **Implement: replace each `todo!()`**
//!
//! Implement `push`, `pop` and `peek_mut`, and a `Drop` that doesn't recurse, so that long
//! lists don't overflow the call stack.
//!
//! ## Hints
//!
//! 1. `Option::take` moves the head out and leaves `None`.
//! 2. The automatically generated drop is recursive: box drops node drops box ... Unlink the
//!    nodes in a loop instead.
//!
//! Check: `cargo ex 14 9`   Run `main`: `cargo ex run 14 9`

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
        todo!()
    }

    fn pop(&mut self) -> Option<T> {
        todo!()
    }

    fn peek_mut(&mut self) -> Option<&mut T> {
        todo!()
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
