//! # Answer 12.3: A vector of closures
//!
//! ## Why
//!
//! `Box<dyn Fn(String) -> String>` erases the closure types. The `+ 'static` on `add` is
//! required because the boxed trait object has that bound by default.

#[derive(Default)]
struct Pipeline {
    steps: Vec<Box<dyn Fn(String) -> String>>,
}

impl Pipeline {
    fn add(mut self, step: impl Fn(String) -> String + 'static) -> Self {
        self.steps.push(Box::new(step));
        self
    }

    fn run(&self, input: &str) -> String {
        self.steps
            .iter()
            .fold(input.to_string(), |text, step| step(text))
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
