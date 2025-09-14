// https://codingbat.com/prob/p107259
use std::collections::HashMap;

pub fn map_ab(mut map: HashMap<String, String>) -> HashMap<String, String> {
    if let (Some(a_value), Some(b_value)) = (map.get("a"), map.get("b")) {
        map.insert("ab".to_string(), a_value.to_owned() + b_value);
    }

    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_map_ab() {
        assert_eq!(
            map_ab(HashMap::from([
                ("a".to_string(), "Hi".to_string()),
                ("b".to_string(), "There".to_string()),
            ])),
            HashMap::from([
                ("a".to_string(), "Hi".to_string()),
                ("ab".to_string(), "HiThere".to_string()),
                ("b".to_string(), "There".to_string()),
            ])
        );

        assert_eq!(
            map_ab(HashMap::from([("a".to_string(), "Hi".to_string()),])),
            HashMap::from([("a".to_string(), "Hi".to_string()),])
        );

        assert_eq!(
            map_ab(HashMap::from([("b".to_string(), "There".to_string()),])),
            HashMap::from([("b".to_string(), "There".to_string()),])
        );
    }
}
