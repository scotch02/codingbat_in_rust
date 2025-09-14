// https://codingbat.com/prob/p126880
use std::iter::zip;

pub fn end_other(s1: &str, s2: &str) -> bool {
    zip(
        s1.chars().rev().flat_map(|ch| ch.to_lowercase()),
        s2.chars().rev().flat_map(|ch| ch.to_lowercase()),
    )
    .all(|(ch1, ch2)| ch1 == ch2)
}

// fn end_other(s1: &str, s2: &str) -> bool {
//     let s1 = s1.to_lowercase();
//     let s2 = s2.to_lowercase();

//     s1.ends_with(&s2) || s2.ends_with(&s1)
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_end_other() {
        assert_eq!(end_other("Hiabc", "abc"), true);
        assert_eq!(end_other("AbC", "HiaBc"), true);
        assert_eq!(end_other("abc", "abXabc"), true);
        assert_eq!(end_other("abcX", "cX"), true);
    }
}
