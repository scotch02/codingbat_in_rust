// https://codingbat.com/prob/p180365
use std::iter::zip;

pub fn score_up(keys: &[&str], answers: &[&str]) -> i32 {
    zip(keys.iter(), answers.iter())
        .map(|(key, answer)| {
            if answer == &"?" {
                0
            } else if answer == key {
                4
            } else {
                -1
            }
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_score_up() {
        assert_eq!(score_up(&["a", "a", "b", "b"], &["a", "c", "b", "c"]), 6);
        assert_eq!(score_up(&["a", "a", "b", "b"], &["a", "a", "b", "c"]), 11);
        assert_eq!(score_up(&["a", "a", "b", "b"], &["a", "a", "b", "b"]), 16);
    }
}
