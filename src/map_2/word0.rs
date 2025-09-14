// https://codingbat.com/prob/p152303
use std::collections::HashMap;

pub fn word0(strings: Vec<&str>) -> HashMap<String, i32> {
    let mut result = HashMap::new();

    for s in strings {
        result.insert(s.to_string(), 0);
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_word0() {
        assert_eq!(
            word0(vec!["a", "b", "a", "b"]),
            HashMap::from([("a".to_string(), 0), ("b".to_string(), 0)])
        );
        assert_eq!(
            word0(vec!["a", "b", "a", "c", "b"]),
            HashMap::from([
                ("a".to_string(), 0),
                ("b".to_string(), 0),
                ("c".to_string(), 0)
            ])
        );
        assert_eq!(
            word0(vec!["c", "b", "a"]),
            HashMap::from([
                ("a".to_string(), 0),
                ("b".to_string(), 0),
                ("c".to_string(), 0)
            ])
        );
    }
}
