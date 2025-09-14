// https://codingbat.com/prob/p194781
pub fn triangle(n: u32) -> u32 {
    if n == 0 { 0 } else { n + triangle(n - 1) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_triangle() {
        assert_eq!(triangle(0), 0);
        assert_eq!(triangle(1), 1);
        assert_eq!(triangle(2), 3);
    }
}
