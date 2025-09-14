// https://codingbat.com/prob/p121236
pub fn words_without<'a>(words: &'a [&'a str], target: &'a str) -> Vec<&'a str> {
    words.iter().copied().filter(|w| w != &target).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_words_without() {
        assert_eq!(words_without(&["a", "b", "c", "a"], "a"), vec!["b", "c"]);
        assert_eq!(
            words_without(&["a", "b", "c", "a"], "b"),
            vec!["a", "c", "a"]
        );
        assert_eq!(
            words_without(&["a", "b", "c", "a"], "c"),
            vec!["a", "b", "a"]
        );
    }
}
