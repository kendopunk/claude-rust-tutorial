//! # Answer 6.15: The read/write index technique
//!
//! ## Why
//!
//! The write index never overtakes the read index, so no unread value is overwritten. A slice
//! can't change its length, so returning the prefix is how to express "this many are valid".
//! `Vec::dedup` does the same and then truncates.

fn dedup(v: &mut [i32]) -> &mut [i32] {
    if v.is_empty() {
        return v;
    }
    let mut write = 1;
    for read in 1..v.len() {
        if v[read] != v[write - 1] {
            v[write] = v[read];
            write += 1;
        }
    }
    &mut v[..write]
}

fn main() {
    // Scratch space: call your code from here and print things.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dedups() {
        assert_eq!(dedup(&mut [1, 1, 2, 3, 3, 3, 1]), [1, 2, 3, 1]);
        assert_eq!(dedup(&mut [7, 7, 7]), [7]);
        assert!(dedup(&mut []).is_empty());
    }
}
