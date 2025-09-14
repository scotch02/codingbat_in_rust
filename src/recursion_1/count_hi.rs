// https://codingbat.com/prob/p184029
/// Given a string, compute recursively (no loops) the number of times lowercase "hi" appears in
/// the string.
use std::str::Chars;

pub fn count_hi_tail(acc: u32, previous_ch: Option<char>, mut chars: Chars) -> u32 {
    let ch = chars.next();
    match (previous_ch, ch) {
        (Some('h'), Some('i')) => count_hi_tail(acc + 1, ch, chars),
        (Some(_), Some(_)) => count_hi_tail(acc, ch, chars),
        (_, _) => acc,
    }
}

pub fn count_hi(s: &str) -> u32 {
    let mut chars = s.chars();
    let previous_ch = chars.next();
    count_hi_tail(0, previous_ch, chars)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_hi() {
        assert_eq!(count_hi("xxhixx"), 1);
        assert_eq!(count_hi("xhixhix"), 2);
        assert_eq!(count_hi("hi"), 1);
        assert_eq!(count_hi("👍xx👍hixx"), 1);
        assert_eq!(count_hi("xhi👍xhix"), 2);
        assert_eq!(count_hi("👍hi"), 1);
    }
}
