//! # Answer 11.15: What 'static really means
//!
//! ## Why
//!
//! `Box<dyn Plugin>` means `Box<dyn Plugin + 'static>`. `T: 'static` says that T contains no
//! borrows shorter than `'static`; owned types like `Greeter` always qualify and can be dropped
//! at any time. It isn't the same as `&'static T`.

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
    fn register<P: Plugin + 'static>(&mut self, plugin: P) {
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
