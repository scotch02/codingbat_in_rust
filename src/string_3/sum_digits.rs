// https://codingbat.com/prob/p197890
pub fn sum_digits(s: &str) -> u32 {
    s.chars().filter_map(|ch| ch.to_digit(10)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sum_digits() {
        assert_eq!(sum_digits("aa1bc2d3"), 6);
        assert_eq!(sum_digits("aa11b33"), 8);
        assert_eq!(sum_digits("Chocolate"), 0);
    }
}
