// https://codingbat.com/prob/p112564
pub fn or_35(n: i32) -> bool {
    n % 3 == 0 || n % 5 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_or_35() {
        assert_eq!(or_35(3), true);
        assert_eq!(or_35(10), true);
        assert_eq!(or_35(8), false);
    }
}
