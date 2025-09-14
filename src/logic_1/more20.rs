// https://codingbat.com/prob/p118290
pub fn more20(n: u32) -> bool {
    (n - 1) % 20 == 0 || (n - 2) % 20 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_more20() {
        assert_eq!(more20(20), false);
        assert_eq!(more20(21), true);
        assert_eq!(more20(22), true);
    }
}
