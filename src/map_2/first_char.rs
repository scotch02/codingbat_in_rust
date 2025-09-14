// https://codingbat.com/prob/p168493
use std::collections::HashMap;

pub fn first_char(strings: Vec<&str>) -> HashMap<char, String> {
    let mut result = HashMap::new();

    for s in strings {
        if let Some(first_char) = s.chars().next() {
            result
                .entry(first_char)
                .or_insert(String::new())
                .push_str(s);
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_first_char() {
        assert_eq!(
            first_char(vec!["salt", "tea", "soda", "toast"]),
            HashMap::from([('s', "saltsoda".to_string()), ('t', "teatoast".to_string())])
        );
        assert_eq!(
            first_char(vec!["aa", "bb", "cc", "aAA", "cCC", "d"]),
            HashMap::from([
                ('a', "aaaAA".to_string()),
                ('b', "bb".to_string()),
                ('c', "cccCC".to_string()),
                ('d', "d".to_string())
            ])
        );
        assert_eq!(first_char(vec![]), HashMap::new());
    }
}
