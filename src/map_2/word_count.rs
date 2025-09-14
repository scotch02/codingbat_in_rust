// https://codingbat.com/prob/p117630
use std::collections::HashMap;

// fn word_count(strings: Vec<&str>) -> HashMap<String, usize> {
//     let mut result = HashMap::new();
//     for s in strings {
//         if let Some(v) = result.get_mut(s) {
//             *v += 1;
//         } else {
//             result.insert(s.to_string(), 1);
//         }
//     }
//     result
// }

pub fn word_count(strings: Vec<&str>) -> HashMap<String, usize> {
    let mut result = HashMap::new();
    for s in strings {
        *result.entry(s.to_string()).or_insert(0) += 1;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_word_count() {
        assert_eq!(
            word_count(vec!["a", "b", "a", "c", "b"]),
            HashMap::from([
                ("a".to_string(), 2),
                ("b".to_string(), 2),
                ("c".to_string(), 1)
            ])
        );
        assert_eq!(
            word_count(vec!["c", "b", "a"]),
            HashMap::from([
                ("a".to_string(), 1),
                ("b".to_string(), 1),
                ("c".to_string(), 1)
            ])
        );
        assert_eq!(
            word_count(vec!["c", "c", "c", "c"]),
            HashMap::from([("c".to_string(), 4)])
        );
    }
}
