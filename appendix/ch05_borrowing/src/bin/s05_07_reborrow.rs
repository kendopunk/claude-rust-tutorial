//! # Answer 5.7: `&mut` moves too
//!
//! ## Why
//!
//! `let alias = v` moves the reference. `&mut *v` *reborrows*: it creates a shorter borrow and
//! `v` is usable again once that ends. Function calls with a known `&mut T` parameter type
//! reborrow automatically, which is why you rarely see this.

fn fill(v: &mut Vec<i32>) -> usize {
    let alias = &mut *v;
    alias.push(1);
    alias.push(2);
    v.push(3);
    v.len()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills() {
        let mut v = vec![0];
        assert_eq!(fill(&mut v), 4);
        assert_eq!(v, [0, 1, 2, 3]);
    }
}
