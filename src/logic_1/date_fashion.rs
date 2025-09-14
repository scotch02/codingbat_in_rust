// https://codingbat.com/prob/p103360
pub fn date_fashion(you: i32, date: i32) -> i32 {
    match (you <= 2, date <= 2, you >= 8, date >= 8) {
        (true, _, _, _) | (_, true, _, _) => 0,
        (_, _, true, _) | (_, _, _, true) => 2,
        _ => 1,
    }
}

// fn date_fashion(you: i32, date: i32) -> i32 {
//     if you <= 2 || date <= 2 {
//         return 0
//     }
//
//     if you >= 8 || date >= 8 {
//         return 2
//     }
//
//     return 1
// }
//
// fn date_fashion(you: i32, date: i32) -> i32 {
//     if you <= 2 || date <= 2 {
//         0
//     } else if you >= 8 || date >= 8 {
//         2
//     } else {
//         1
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_date_fashion() {
        assert_eq!(date_fashion(5, 10), 2);
        assert_eq!(date_fashion(5, 2), 0);
        assert_eq!(date_fashion(5, 5), 1);
    }
}
