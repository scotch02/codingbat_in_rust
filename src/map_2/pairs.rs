// https://codingbat.com/prob/p126332
use std::collections::HashMap;

pub fn pairs(strings: Vec<&str>) -> HashMap<char, char> {
    strings
        .iter()
        .filter_map(|s| {
            let mut chars = s.chars();
            if let (Some(a), Some(b)) = (chars.next(), chars.next_back()) {
                Some((a, b))
            } else {
                None
            }
        })
        .collect::<HashMap<_, _>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pairs() {
        assert_eq!(
            pairs(vec!["code", "bug"]),
            HashMap::from([('b', 'g'), ('c', 'e')])
        );
        assert_eq!(
            pairs(vec!["man", "moon", "main"]),
            HashMap::from([('m', 'n')])
        );
        assert_eq!(
            pairs(vec!["man", "moon", "good", "night"]),
            HashMap::from([('g', 'd'), ('m', 'n'), ('n', 't')])
        );
    }
}
