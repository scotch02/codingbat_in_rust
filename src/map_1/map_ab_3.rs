// https://codingbat.com/prob/p115012
use std::collections::HashMap;

pub fn map_ab_3<'lt>(mut map: HashMap<&'lt str, &'lt str>) -> HashMap<&'lt str, &'lt str> {
    let contains_key_a = map.contains_key("a");
    let contains_key_b = map.contains_key("b");

    if contains_key_a ^ contains_key_b {
        if contains_key_a {
            map.insert("b", map.get("a").unwrap());
        }
        if contains_key_b {
            map.insert("a", map.get("b").unwrap());
        }
    }

    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_map_ab_3() {
        assert_eq!(
            map_ab_3(HashMap::from([("a", "aaa"), ("c", "cake"),])),
            HashMap::from([("a", "aaa"), ("b", "aaa"), ("c", "cake")])
        );

        assert_eq!(
            map_ab_3(HashMap::from([("b", "bbb"), ("c", "cake"),])),
            HashMap::from([("a", "bbb"), ("b", "bbb"), ("c", "cake")])
        );

        assert_eq!(
            map_ab_3(HashMap::from([("a", "aaa"), ("b", "bbb"), ("c", "cake"),])),
            HashMap::from([("a", "aaa"), ("b", "bbb"), ("c", "cake")])
        );
    }
}
