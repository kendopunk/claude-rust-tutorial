//! # 13.11: Making a type work with `for`
//!
//! **Fix it: this file does not compile yet**
//!
//! Implement `IntoIterator` for `&Playlist` and for `Playlist`, so that both kinds of loop in
//! the tests work.
//!
//! ## Hints
//!
//! 1. `for x in &p` calls `into_iter` on a `&Playlist`, so that's the type to implement it for.
//! 2. You can reuse `Vec`'s own iterator types: `std::vec::IntoIter<T>` and
//!    `std::slice::Iter<'a, T>`.
//!
//! Check: `cargo ex 13 11`   Run `main`: `cargo ex run 13 11`

struct Playlist {
    songs: Vec<String>,
}

// Two impls go here.

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loops() {
        let p = Playlist {
            songs: vec!["a".into(), "bb".into()],
        };
        let mut len = 0;
        for song in &p {
            len += song.len();
        }
        assert_eq!(len, 3);
        let mut owned: Vec<String> = vec![];
        for song in p {
            owned.push(song);
        }
        assert_eq!(owned, ["a", "bb"]);
    }
}
