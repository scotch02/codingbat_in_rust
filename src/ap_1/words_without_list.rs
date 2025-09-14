// https://codingbat.com/prob/p183407
pub fn words_without_list<'a>(words: &'a [&'a str], len: usize) -> Vec<&'a str> {
    words
        .iter()
        .copied()
        .filter(|w| w.chars().count() != len)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_words_without_list() {
        assert_eq!(
            words_without_list(&["a", "bb", "b", "ccc"], 1),
            vec!["bb", "ccc"]
        );
        assert_eq!(
            words_without_list(&["a", "bb", "b", "ccc"], 3),
            vec!["a", "bb", "b"]
        );
        assert_eq!(
            words_without_list(&["a", "bb", "b", "ccc"], 4),
            vec!["a", "bb", "b", "ccc"]
        );
    }
}
