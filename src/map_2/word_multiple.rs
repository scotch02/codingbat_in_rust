// https://codingbat.com/prob/p190862
use std::collections::HashMap;

// fn word_multiple(strings: Vec<&str>) -> HashMap<String, bool> {
//     let mut result = HashMap::new();

//     // for s in strings {
//     //     if let Some(multiple) = result.get_mut(s) {
//     //         *multiple = true;
//     //     } else {
//     //         result.insert(s.to_string(), false);
//     //     }
//     // }

//     for s in strings {
//         result
//             .entry(s.to_string())
//             .and_modify(|v| *v = true)
//             .or_insert(false);
//     }

//     result
// }

pub fn word_multiple(strings: Vec<&str>) -> HashMap<String, bool> {
    let mut result = HashMap::new();

    // for s in strings {
    //     if let Some(multiple) = result.get_mut(s) {
    //         *multiple = true;
    //     } else {
    //         result.insert(s.to_string(), false);
    //     }
    // }

    for s in strings {
        result
            .entry(s.to_string())
            .and_modify(|v| *v = true)
            .or_insert(false);
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_word_multiple() {
        assert_eq!(
            word_multiple(vec!["a", "b", "a", "c", "b"]),
            HashMap::from([
                ("a".to_string(), true),
                ("b".to_string(), true),
                ("c".to_string(), false)
            ])
        );
        assert_eq!(
            word_multiple(vec!["c", "b", "a"]),
            HashMap::from([
                ("a".to_string(), false),
                ("b".to_string(), false),
                ("c".to_string(), false)
            ])
        );
        assert_eq!(
            word_multiple(vec!["c", "c", "c", "c"]),
            HashMap::from([("c".to_string(), true)])
        );
    }
}
