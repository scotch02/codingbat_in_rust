// https://codingbat.com/prob/p115011
use std::collections::HashMap;

pub fn map_ab_2<'lt>(mut map: HashMap<&'lt str, &'lt str>) -> HashMap<&'lt str, &'lt str> {
    if map.get("a") == map.get("b") {
        map.remove("a");
        map.remove("b");
    }

    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_map_ab_2() {
        assert_eq!(
            map_ab_2(HashMap::from([("a", "aaa"), ("b", "aaa"), ("c", "cake"),])),
            HashMap::from([("c", "cake")])
        );

        assert_eq!(
            map_ab_2(HashMap::from([("a", "aaa"), ("b", "bbb"),])),
            HashMap::from([("a", "aaa"), ("b", "bbb")])
        );

        assert_eq!(
            map_ab_2(HashMap::from([("a", "aaa"), ("b", "bbb"), ("c", "aaa"),])),
            HashMap::from([("a", "aaa"), ("b", "bbb"), ("c", "aaa")])
        );
    }
}
