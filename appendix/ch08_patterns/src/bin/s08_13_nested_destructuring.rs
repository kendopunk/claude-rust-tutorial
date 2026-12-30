//! # Answer 8.13: Reaching into nested data
//!
//! ## Why
//!
//! A pattern mirrors the shape of the data, so one arm can test some fields and bind others. In
//! an or-pattern each alternative must bind the same names (here, none).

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
    match event {
        Event::Click {
            at: Point { x: 0, y: 0 },
            ..
        } => "origin".to_string(),
        Event::Click {
            at: Point { x: 0, .. } | Point { y: 0, .. },
            ..
        } => "axis".to_string(),
        Event::Click {
            at: Point { x, y },
            button: Button::Left,
        } => format!("left at {x},{y}"),
        Event::Click { .. } => "click".to_string(),
        Event::Key {
            code,
            modifiers: (true, _),
        } => format!("ctrl+{code}"),
        Event::Key { code, .. } => code.to_string(),
    }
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
