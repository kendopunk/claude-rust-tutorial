//! # Answer 13.11: Making a type work with `for`
//!
//! ## Why
//!
//! There are up to three impls: `T`, `&T` and `&mut T`, yielding owned items, references and
//! mutable references. The lifetime in `impl<'a> IntoIterator for &'a Playlist` links the items
//! to the borrow.

struct Playlist {
    songs: Vec<String>,
}

impl IntoIterator for Playlist {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;
    fn into_iter(self) -> Self::IntoIter {
        self.songs.into_iter()
    }
}

impl<'a> IntoIterator for &'a Playlist {
    type Item = &'a String;
    type IntoIter = std::slice::Iter<'a, String>;
    fn into_iter(self) -> Self::IntoIter {
        self.songs.iter()
    }
}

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
