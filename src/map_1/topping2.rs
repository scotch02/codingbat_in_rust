// https://codingbat.com/prob/p196458
use std::collections::HashMap;

// fn topping2(mut map: HashMap<String, String>) -> HashMap<String, String> {
//     if let Some(ice_cream_value) = map.get("ice cream") {
//         map.insert("yogurt".to_string(), ice_cream_value.to_string());
//     }

//     if map.contains_key("spinach") {
//         map.insert("spinach".to_string(), "nuts".to_string());
//     }

//     map
// }

pub fn topping2(mut map: HashMap<String, String>) -> HashMap<String, String> {
    // If "ice cream" exists, copy its value to "yogurt"
    if let Some(ice_cream_value) = map.get("ice cream") {
        map.insert("yogurt".to_string(), ice_cream_value.clone());
    }

    // If "spinach" exists, change its value to "nuts"
    if let Some(spinach_value) = map.get_mut("spinach") {
        *spinach_value = "nuts".to_string();
    }

    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_topping2() {
        assert_eq!(
            topping2(HashMap::from([(
                "ice cream".to_string(),
                "cherry".to_string()
            ),])),
            HashMap::from([
                ("yogurt".to_string(), "cherry".to_string()),
                ("ice cream".to_string(), "cherry".to_string()),
            ])
        );

        assert_eq!(
            topping2(HashMap::from([
                ("spinach".to_string(), "dirt".to_string()),
                ("ice cream".to_string(), "cherry".to_string()),
            ])),
            HashMap::from([
                ("yogurt".to_string(), "cherry".to_string()),
                ("spinach".to_string(), "nuts".to_string()),
                ("ice cream".to_string(), "cherry".to_string()),
            ])
        );

        assert_eq!(
            topping2(HashMap::from([("yogurt".to_string(), "salt".to_string()),])),
            HashMap::from([("yogurt".to_string(), "salt".to_string()),])
        );
    }
}
