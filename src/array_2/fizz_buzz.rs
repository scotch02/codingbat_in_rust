// https://codingbat.com/prob/p153059
pub fn fizz_buzz(start: usize, end: usize) -> Vec<String> {
    (start..end)
        .map(|i| match (i % 5, i % 3) {
            (0, 0) => "FizzBuzz".to_string(),
            (0, _) => "Buzz".to_string(),
            (_, 0) => "Fizz".to_string(),
            _ => i.to_string(),
        })
        .collect()
}

// fn fizz_buzz(start: usize, end: usize) -> Vec<String> {
//     (start..end).map(|i| {
//         if i % 5 == 0 && i % 3 == 0 {
//             "FizzBuzz".to_string()
//         } else if i % 5 == 0 {
//             "Buzz".to_string()
//         } else if i % 3 == 0 {
//             "Fizz".to_string()
//         } else {
//             i.to_string()
//         }
//     })
//     .collect()
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fizz_buzz() {
        assert_eq!(fizz_buzz(1, 6), vec!["1", "2", "Fizz", "4", "Buzz"]);
        assert_eq!(
            fizz_buzz(1, 8),
            vec!["1", "2", "Fizz", "4", "Buzz", "Fizz", "7"]
        );
        assert_eq!(
            fizz_buzz(1, 11),
            vec![
                "1", "2", "Fizz", "4", "Buzz", "Fizz", "7", "8", "Fizz", "Buzz"
            ]
        );
    }
}
