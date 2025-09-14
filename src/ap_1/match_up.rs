// https://codingbat.com/prob/p139677
use std::iter::zip;

pub fn match_up(a: &[&str], b: &[&str]) -> usize {
    zip(a.iter(), b.iter())
        .filter(|(s1, s2)| {
            !s1.is_empty() && !s2.is_empty() && s1.chars().next() == s2.chars().next()
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_match_up() {
        assert_eq!(match_up(&["aa", "bb", "cc"], &["aaa", "xx", "bb"]), 1);
        assert_eq!(match_up(&["aa", "bb", "cc"], &["aaa", "b", "bb"]), 2);
        assert_eq!(match_up(&["aa", "bb", "cc"], &["", "", "ccc"]), 1);
    }
}
