// https://codingbat.com/prob/p148813
use std::collections::HashMap;

pub fn map_share<'lt1>(mut map: HashMap<&'lt1 str, &'lt1 str>) -> HashMap<&'lt1 str, &'lt1 str> {
    if let Some(value) = map.get("a").copied() {
        map.insert("b", value);
    }

    map.remove("c");

    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_map_share() {
        assert_eq!(
            map_share(HashMap::from([("a", "aaa"), ("b", "bbb"), ("c", "ccc"),])),
            HashMap::from([("a", "aaa"), ("b", "aaa")])
        );

        assert_eq!(
            map_share(HashMap::from([("b", "xyz"), ("c", "ccc"),])),
            HashMap::from([("b", "xyz")])
        );

        assert_eq!(
            map_share(HashMap::from([("a", "aaa"), ("c", "meh"), ("d", "hi"),])),
            HashMap::from([("a", "aaa"), ("b", "aaa"), ("d", "hi")])
        );
    }
}
