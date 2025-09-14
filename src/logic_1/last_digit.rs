// https://codingbat.com/prob/p169213
pub fn last_digit(a: u32, b: u32, c: u32) -> bool {
    let ld_a = a % 10;
    let ld_b = b % 10;
    let ld_c = c % 10;

    ld_a == ld_b || ld_a == ld_c || ld_b == ld_c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_last_digit() {
        assert_eq!(last_digit(23, 19, 13), true);
        assert_eq!(last_digit(23, 19, 12), false);
        assert_eq!(last_digit(23, 19, 3), true);
    }
}
