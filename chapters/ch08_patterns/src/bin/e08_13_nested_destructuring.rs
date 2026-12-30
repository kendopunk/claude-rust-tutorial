//! # 8.13: Reaching into nested data
//!
//! **Implement: replace each `todo!()`**
//!
//! Write `label` as one `match` that destructures the whole event at once:
//! - a click at the origin: `"origin"`
//! - a click on either axis: `"axis"`
//! - any other click with the left button: `"left at x,y"`
//! - any other click: `"click"`
//! - a key press with ctrl held: `"ctrl+K"`
//! - any other key: `"K"`
//!
//! ## Hints
//!
//! 1. Patterns nest: literals, bindings and `..` can appear at any level.
//! 2. Or-patterns also work deep inside: `Point { x: 0, .. } | Point { y: 0, .. }`.
//!
//! Check: `cargo ex 8 13`   Run `main`: `cargo ex run 8 13`

struct Point {
    x: i32,
    y: i32,
}

enum Button {
    Left,
    Right,
}

enum Event {
    Click { at: Point, button: Button },
    Key { code: char, modifiers: (bool, bool) }, // (ctrl, shift)
}

fn label(event: &Event) -> String {
    todo!()
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn click(x: i32, y: i32, button: Button) -> String {
        label(&Event::Click {
            at: Point { x, y },
            button,
        })
    }
    #[test]
    fn clicks() {
        assert_eq!(click(0, 0, Button::Right), "origin");
        assert_eq!(click(0, 5, Button::Left), "axis");
        assert_eq!(click(5, 0, Button::Left), "axis");
        assert_eq!(click(1, 2, Button::Left), "left at 1,2");
        assert_eq!(click(1, 2, Button::Right), "click");
    }
    #[test]
    fn keys() {
        assert_eq!(
            label(&Event::Key {
                code: 'K',
                modifiers: (true, true)
            }),
            "ctrl+K"
        );
        assert_eq!(
            label(&Event::Key {
                code: 'K',
                modifiers: (false, true)
            }),
            "K"
        );
    }
}
