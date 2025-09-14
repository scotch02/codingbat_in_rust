// https://codingbat.com/prob/p150113
use std::collections::{HashMap, HashSet};

#[allow(dead_code)] // I don't understand why it is dead
pub fn first_swap(mut strings: Vec<&str>) -> Vec<&str> {
    let mut map = HashMap::new();
    let mut swapped = HashSet::new();

    for idx in 0..strings.len() {
        if let Some(ch) = strings[idx].chars().next() {
            if swapped.contains(&ch) {
                continue;
            }

            if let Some(&prev_idx) = map.get(&ch) {
                strings.swap(prev_idx, idx);
                map.remove(&ch);
                swapped.insert(ch);
            } else {
                map.insert(ch, idx);
            }
        }
    }

    strings
}

// use std::collections::HashMap;

// fn first_swap(mut strings: Vec<&str>) -> Vec<&str> {
//     let mut map = HashMap::new();
//
//     for idx in 0..strings.len() {
//         if let Some(first_char) = strings[idx].chars().next() {
//             if let Some(position_opt) = map.get_mut(&first_char) {
//                 if let Some(position) = *position_opt {
//                     strings.swap(position, idx);
//                     map.insert(first_char, None);
//                 }
//             } else {
//                 map.insert(first_char, Some(idx));
//             }
//         }
//     }
//
//     strings
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_first_swap() {
        assert_eq!(first_swap(vec!["ab", "ac"]), vec!["ac", "ab"]);
        assert_eq!(
            first_swap(vec!["ax", "bx", "cx", "cy", "by", "ay", "aaa", "azz"]),
            vec!["ay", "by", "cy", "cx", "bx", "ax", "aaa", "azz"]
        );
        assert_eq!(
            first_swap(vec!["ax", "bx", "ay", "by", "ai", "aj", "bx", "by"]),
            vec!["ay", "by", "ax", "bx", "ai", "aj", "bx", "by"]
        );
    }
}
