// https://codingbat.com/prob/p179196
pub fn less_by_10(a: i32, b: i32, c: i32) -> bool {
    (a - b).abs() >= 10 || (a - c).abs() >= 10 || (b - c).abs() >= 10
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_less_by_10() {
        assert_eq!(less_by_10(1, 7, 11), true);
        assert_eq!(less_by_10(1, 7, 10), false);
        assert_eq!(less_by_10(11, 1, 7), true);
    }
}
