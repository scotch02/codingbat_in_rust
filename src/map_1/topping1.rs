// https://codingbat.com/prob/p182712
use std::collections::HashMap;

// fn topping1(mut map: HashMap<String, String>) -> HashMap<String, String> {
//     if let Some(_) = map.get("ice cream") {
//         map.insert("ice cream".to_string(), "cherry".to_string());
//     }

//     map.insert("bread".to_string(), "butter".to_string());

//     map
// }

pub fn topping1(mut map: HashMap<String, String>) -> HashMap<String, String> {
    if map.contains_key("ice cream") {
        map.insert("ice cream".to_string(), "cherry".to_string());
    }

    map.insert("bread".to_string(), "butter".to_string());

    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_topping1() {
        assert_eq!(
            topping1(HashMap::from([(
                "ice cream".to_string(),
                "peanuts".to_string()
            ),])),
            HashMap::from([
                ("bread".to_string(), "butter".to_string()),
                ("ice cream".to_string(), "cherry".to_string()),
            ])
        );

        assert_eq!(
            topping1(HashMap::from([])),
            HashMap::from([("bread".to_string(), "butter".to_string()),])
        );

        assert_eq!(
            topping1(HashMap::from([(
                "pancake".to_string(),
                "syrup".to_string()
            ),])),
            HashMap::from([
                ("bread".to_string(), "butter".to_string()),
                ("pancake".to_string(), "syrup".to_string()),
            ])
        );
    }
}
