// https://codingbat.com/prob/p124620
pub fn words_count(words: &[&str], len: usize) -> usize {
    let mut count = 0;
    for w in words {
        let w_len = w.chars().count();
        if w_len == len {
            count += 1;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_words_count() {
        assert_eq!(words_count(&["a", "bb", "b", "ccc"], 1), 2);
        assert_eq!(words_count(&["a", "bb", "b", "ccc"], 3), 1);
        assert_eq!(words_count(&["a", "bb", "b", "ccc"], 4), 0);
    }
}
