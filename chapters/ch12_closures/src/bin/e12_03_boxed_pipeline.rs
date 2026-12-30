//! # 12.3: A vector of closures
//!
//! **Implement: replace each `todo!()`**
//!
//! Build a text pipeline. `add` appends a step, and `run` feeds the text through all the steps
//! in order.
//!
//! ## Hints
//!
//! 1. Every closure has its own type, so a `Vec` has to hold them behind something uniform.
//! 2. `fold` fits "pass a value through a list of steps".
//!
//! Check: `cargo ex 12 3`   Run `main`: `cargo ex run 12 3`

#[derive(Default)]
struct Pipeline {
    steps: Vec<Box<dyn Fn(String) -> String>>,
}

impl Pipeline {
    fn add(mut self, step: impl Fn(String) -> String + 'static) -> Self {
        todo!()
    }

    fn run(&self, input: &str) -> String {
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
    fn runs_in_order() {
        let suffix = String::from("!");
        let p = Pipeline::default()
            .add(|s| s.trim().to_string())
            .add(|s| s.to_uppercase())
            .add(move |s| s + &suffix);
        assert_eq!(p.run("  hi "), "HI!");
        assert_eq!(p.run("yo"), "YO!");
        assert_eq!(Pipeline::default().run(" x"), " x");
    }
}
