//! # 11.15: What 'static really means
//!
//! **Fix it: this file does not compile yet**
//!
//! `Registry` stores boxed trait objects, and `register` accepts any plugin. The compiler wants
//! a promise about references inside `P`. Add the right bound, and convince yourself that it
//! doesn't force plugins to live forever.
//!
//! ## Hints
//!
//! 1. `Box<dyn Plugin>` in a struct field has an implied lifetime bound.
//! 2. Is `T: 'static` a statement about how long a value *lives*, or about what it *contains*?
//!
//! Check: `cargo ex 11 15`   Run `main`: `cargo ex run 11 15`

trait Plugin {
    fn run(&self) -> String;
}

struct Greeter {
    name: String,
}

impl Plugin for Greeter {
    fn run(&self) -> String {
        format!("hello {}", self.name)
    }
}

#[derive(Default)]
struct Registry {
    plugins: Vec<Box<dyn Plugin>>,
}

impl Registry {
    fn register<P: Plugin>(&mut self, plugin: P) {
        self.plugins.push(Box::new(plugin));
    }

    fn run_all(&self) -> Vec<String> {
        self.plugins.iter().map(|p| p.run()).collect()
    }
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owned_values_are_fine() {
        let mut r = Registry::default();
        for n in 0..2 {
            r.register(Greeter {
                name: format!("#{n}"),
            });
        }
        assert_eq!(r.run_all(), ["hello #0", "hello #1"]);
    }
}
