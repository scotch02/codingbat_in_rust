// https://codingbat.com/prob/p133158
pub fn less20(n: u32) -> bool {
    (n + 1) % 20 == 0 || (n + 2) % 20 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_less20() {
        assert_eq!(less20(18), true);
        assert_eq!(less20(19), true);
        assert_eq!(less20(20), false);
    }
}
