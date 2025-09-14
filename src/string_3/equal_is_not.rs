// https://codingbat.com/prob/p141736
pub fn equal_is_not(s: &str) -> bool {
    s.matches("is").count() == s.matches("not").count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_equal_is_not() {
        assert_eq!(equal_is_not("This is not"), false);
        assert_eq!(equal_is_not("This is notnot"), true);
        assert_eq!(equal_is_not("noisxxnotyynotxisi"), true);
    }
}
