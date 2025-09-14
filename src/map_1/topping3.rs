// https://codingbat.com/prob/p128461
use std::collections::HashMap;

// fn topping3(mut map: HashMap<String, String>) -> HashMap<String, String> {
//     if let Some(potato_value) = map.get("potato") {
//         map.insert("fries".to_string(), potato_value.clone());
//     }

//     if let Some(salad_value) = map.get("salad") {
//         map.insert("spinach".to_string(), salad_value.clone());
//     }

//     map
// }

pub fn topping3(mut map: HashMap<String, String>) -> HashMap<String, String> {
    // Copy "potato" value to "fries" if "potato" exists
    if let Some(potato_value) = map.get("potato").cloned() {
        map.insert("fries".to_string(), potato_value);
    }

    // Copy "salad" value to "spinach" if "salad" exists
    if let Some(salad_value) = map.get("salad").cloned() {
        map.insert("spinach".to_string(), salad_value);
    }

    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_topping3() {
        assert_eq!(
            topping3(HashMap::from([(
                "potato".to_string(),
                "ketchup".to_string()
            ),])),
            HashMap::from([
                ("potato".to_string(), "ketchup".to_string()),
                ("fries".to_string(), "ketchup".to_string()),
            ])
        );

        assert_eq!(
            topping3(HashMap::from([(
                "potato".to_string(),
                "butter".to_string()
            ),])),
            HashMap::from([
                ("potato".to_string(), "butter".to_string()),
                ("fries".to_string(), "butter".to_string()),
            ])
        );

        assert_eq!(
            topping3(HashMap::from([
                ("salad".to_string(), "oil".to_string()),
                ("potato".to_string(), "ketchup".to_string()),
            ])),
            HashMap::from([
                ("spinach".to_string(), "oil".to_string()),
                ("salad".to_string(), "oil".to_string()),
                ("potato".to_string(), "ketchup".to_string()),
                ("fries".to_string(), "ketchup".to_string()),
            ])
        );
    }
}
