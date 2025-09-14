// https://codingbat.com/prob/p113261
pub fn two_as_one(a: i32, b: i32, c: i32) -> bool {
    a + b == c || a + c == b || b + c == a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_two_as_one() {
        assert_eq!(two_as_one(1, 2, 3), true);
        assert_eq!(two_as_one(3, 1, 2), true);
        assert_eq!(two_as_one(3, 2, 2), false);
    }
}
