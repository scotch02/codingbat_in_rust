// https://codingbat.com/prob/p183837
pub fn words_front<'a>(words: &'a [&'a str], n: usize) -> Vec<&'a str> {
    words[..n].to_vec()
}

// fn words_front<'a>(words: &'a [&'a str], n: usize) -> Vec<&'a str> {
//     words.iter()
//         .copied()
//         .take(n)
//         .collect()
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_words_front() {
        assert_eq!(words_front(&["a", "b", "c", "d"], 1), vec!["a"]);
        assert_eq!(words_front(&["a", "b", "c", "d"], 2), vec!["a", "b"]);
        assert_eq!(words_front(&["a", "b", "c", "d"], 3), vec!["a", "b", "c"]);
    }
}
