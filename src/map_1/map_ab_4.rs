// https://codingbat.com/prob/p136950
use std::collections::HashMap;

pub fn map_ab_4<'lt>(mut map: HashMap<&'lt str, &'lt str>) -> HashMap<&'lt str, &'lt str> {
    if let (Some(a_value), Some(b_value)) = (map.get("a"), map.get("b")) {
        if a_value.len() > b_value.len() {
            map.insert("c", a_value);
        } else if b_value.len() > a_value.len() {
            map.insert("c", b_value);
        } else {
            map.insert("a", "");
            map.insert("b", "");
        }
    }

    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_map_ab_4() {
        assert_eq!(
            map_ab_4(HashMap::from([("a", "aaa"), ("b", "bb"), ("c", "cake"),])),
            HashMap::from([("a", "aaa"), ("b", "bb"), ("c", "aaa")])
        );

        assert_eq!(
            map_ab_4(HashMap::from([("a", "aa"), ("b", "bbb"), ("c", "cake"),])),
            HashMap::from([("a", "aa"), ("b", "bbb"), ("c", "bbb")])
        );

        assert_eq!(
            map_ab_4(HashMap::from([("a", "aa"), ("b", "bbb"),])),
            HashMap::from([("a", "aa"), ("b", "bbb"), ("c", "bbb")])
        );
    }
}
