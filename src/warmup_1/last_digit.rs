// https://codingbat.com/prob/p125339
pub fn last_digit(a: i32, b: i32) -> bool {
    a % 10 == b % 10
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_last_digit() {
        assert_eq!(last_digit(7, 17), true);
        assert_eq!(last_digit(6, 17), false);
        assert_eq!(last_digit(3, 113), true);
    }
}
