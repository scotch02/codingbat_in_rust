// https://codingbat.com/prob/p137742
pub fn love6(a: i32, b: i32) -> bool {
    (a == 6 || b == 6) || a + b == 6 || (a - b).abs() == 6
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_love6() {
        assert_eq!(love6(6, 4), true);
        assert_eq!(love6(4, 5), false);
        assert_eq!(love6(1, 5), true);
    }
}
