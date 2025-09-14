// https://codingbat.com/prob/p100962
pub fn special_eleven(n: u32) -> bool {
    n % 11 == 0 || (n - 1) % 11 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_special_eleven() {
        assert_eq!(special_eleven(22), true);
        assert_eq!(special_eleven(23), true);
        assert_eq!(special_eleven(24), false);
    }
}
