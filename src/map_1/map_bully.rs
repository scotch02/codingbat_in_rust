// https://codingbat.com/prob/p197888
use std::collections::HashMap;

pub fn map_bully<'a>(mut map: HashMap<&'a str, &'a str>) -> HashMap<&'a str, &'a str> {
    if let Some(value) = map.get("a").copied() {
        map.insert("a", "");
        map.insert("b", value);
    }

    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_map_bully() {
        assert_eq!(
            map_bully(HashMap::from([("a", "candy"), ("b", "dirt"),])),
            HashMap::from([("a", ""), ("b", "candy")])
        );

        assert_eq!(
            map_bully(HashMap::from([("a", "candy")])),
            HashMap::from([("a", ""), ("b", "candy")])
        );

        assert_eq!(
            map_bully(HashMap::from([
                ("a", "candy"),
                ("b", "carrot"),
                ("c", "meh"),
            ])),
            HashMap::from([("a", ""), ("b", "candy"), ("c", "meh")])
        );
    }
}
