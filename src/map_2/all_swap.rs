// https://codingbat.com/prob/p134133
use std::collections::HashMap;

#[allow(dead_code)]
pub fn all_swap(mut strings: Vec<&str>) -> Vec<&str> {
    let mut map = HashMap::new();

    for idx in 0..strings.len() {
        if let Some(first_char) = strings[idx].chars().next() {
            if let Some(position) = map.remove(&first_char) {
                strings.swap(position, idx);
            } else {
                map.insert(first_char, idx);
            }
        }
    }

    strings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_swap() {
        assert_eq!(all_swap(vec!["ab", "ac"]), vec!["ac", "ab"]);
        assert_eq!(
            all_swap(vec!["ax", "bx", "cx", "cy", "by", "ay", "aaa", "azz"]),
            vec!["ay", "by", "cy", "cx", "bx", "ax", "azz", "aaa"]
        );
        assert_eq!(
            all_swap(vec!["ax", "bx", "ay", "by", "ai", "aj", "bx", "by"]),
            vec!["ay", "by", "ax", "bx", "aj", "ai", "by", "bx"]
        );
    }
}
