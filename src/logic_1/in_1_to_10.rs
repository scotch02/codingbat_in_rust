// https://codingbat.com/prob/p137365
#[allow(clippy::manual_range_contains)]
pub fn in_1_to_10(n: i32, outside_mode: bool) -> bool {
    if outside_mode {
        n <= 1 || n >= 10
    } else {
        n >= 1 && n <= 10
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_in_1_to_10() {
        assert_eq!(in_1_to_10(5, false), true);
        assert_eq!(in_1_to_10(11, false), false);
        assert_eq!(in_1_to_10(11, true), true);
    }
}
