//! # 11.12: Making a trait usable as dyn
//!
//! **Fix it: this file does not compile yet**
//!
//! A generic method can't go in a vtable, so `dyn Visitor` is rejected. Keep `visit_all`
//! available on concrete types while making `Box<dyn Visitor>` possible. Change only the trait.
//!
//! ## Hints
//!
//! 1. How many vtable entries would a generic method need?
//! 2. You can exempt a single method from being callable on `dyn` with a `where` clause.
//!
//! Check: `cargo ex 11 12`   Run `main`: `cargo ex run 11 12`

trait Visitor {
    fn visit(&mut self, value: i32);
    fn result(&self) -> i32;

    fn visit_all<I: IntoIterator<Item = i32>>(&mut self, values: I) {
        for v in values {
            self.visit(v);
        }
    }
}

struct Counter(i32);
struct Summer(i32);

impl Visitor for Counter {
    fn visit(&mut self, _: i32) {
        self.0 += 1;
    }
    fn result(&self) -> i32 {
        self.0
    }
}

impl Visitor for Summer {
    fn visit(&mut self, value: i32) {
        self.0 += value;
    }
    fn result(&self) -> i32 {
        self.0
    }
}

fn run(mut visitors: Vec<Box<dyn Visitor>>, values: &[i32]) -> Vec<i32> {
    for v in &mut visitors {
        for &value in values {
            v.visit(value);
        }
    }
    visitors.iter().map(|v| v.result()).collect()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dynamic() {
        assert_eq!(
            run(vec![Box::new(Counter(0)), Box::new(Summer(0))], &[5, 6]),
            [2, 11]
        );
    }
    #[test]
    fn concrete() {
        let mut s = Summer(0);
        s.visit_all([1, 2, 3]);
        assert_eq!(s.result(), 6);
    }
}
