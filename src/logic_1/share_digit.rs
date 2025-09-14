// https://codingbat.com/prob/p153748
pub fn share_digit(a: i32, b: i32) -> bool {
    let a_digits = [a / 10, a % 10];
    let b_digits = [b / 10, b % 10];

    b_digits.iter().any(|&b_digit| a_digits.contains(&b_digit))
}

// fn share_digit(a: i32, b: i32) -> bool {
//     let a_digits = [a / 10, a % 10];
//     let b_digits = [b / 10, b % 10];
//
//     for b_digit in b_digits {
//         if a_digits.contains(&b_digit) {
//             return true
//         }
//     }
//
//     false
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_share_digit() {
        assert_eq!(share_digit(12, 23), true);
        assert_eq!(share_digit(12, 43), false);
        assert_eq!(share_digit(12, 44), false);
    }
}
