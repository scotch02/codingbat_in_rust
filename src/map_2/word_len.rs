// https://codingbat.com/prob/p125327
use std::collections::HashMap;

pub fn word_len(strings: Vec<&str>) -> HashMap<String, usize> {
    let mut result = HashMap::new();

    for s in strings {
        result.insert(s.to_string(), s.len());
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_word_len() {
        assert_eq!(
            word_len(vec!["a", "bb", "a", "bb"]),
            HashMap::from([("bb".to_string(), 2), ("a".to_string(), 1)])
        );
        assert_eq!(
            word_len(vec!["this", "and", "that", "and"]),
            HashMap::from([
                ("that".to_string(), 4),
                ("and".to_string(), 3),
                ("this".to_string(), 4)
            ])
        );
        assert_eq!(
            word_len(vec!["code", "code", "code", "bug"]),
            HashMap::from([("code".to_string(), 4), ("bug".to_string(), 3)])
        );
    }
}
