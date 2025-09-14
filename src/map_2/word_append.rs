// https://codingbat.com/prob/p103593
use std::collections::HashMap;

pub fn word_append(strings: Vec<&str>) -> String {
    let mut counts = HashMap::new();
    let mut result = String::new();

    for s in strings {
        let count = counts.entry(s).or_insert(0);
        *count += 1;
        if *count % 2 == 0 {
            result.push_str(s);
        }
    }

    result
}

// fn word_append(strings: Vec<&str>) -> String {
//     let mut counts = HashMap::new();
//     strings
//         .into_iter()
//         .filter_map(|s| {
//             let count = counts.entry(s).or_insert(0);
//             *count += 1;
//             if *count % 2 == 0 {
//                 Some(s)
//             } else {
//                 None
//             }
//         })
//         .collect()
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_word_append() {
        assert_eq!(word_append(vec!["a", "b", "a"]), "a");
        assert_eq!(word_append(vec!["a", "b", "a", "c", "a", "d", "a"]), "aa");
        assert_eq!(word_append(vec!["a", "", "a"]), "a");
    }
}
