// https://codingbat.com/prob/p143482
// gpt
pub fn user_compare(a_name: &str, a_id: i32, b_name: &str, b_id: i32) -> i32 {
    use std::cmp::Ordering;

    match a_name.cmp(b_name) {
        Ordering::Less => -1,
        Ordering::Greater => 1,
        Ordering::Equal => match a_id.cmp(&b_id) {
            Ordering::Less => -1,
            Ordering::Greater => 1,
            Ordering::Equal => 0,
        },
    }
}

// fn user_compare(a_name: &str, a_id: i32, b_name: &str, b_id: i32) -> i32 {
//     if a_name > b_name {
//         1
//     } else if b_name > a_name {
//         -1
//     } else if a_id > b_id {
//         1
//     } else if b_id > a_id {
//         -1
//     } else {
//         0
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_compare() {
        assert_eq!(user_compare("bb", 1, "zz", 2), -1);
        assert_eq!(user_compare("bb", 1, "aa", 2), 1);
        assert_eq!(user_compare("bb", 1, "bb", 1), 0);
    }
}
