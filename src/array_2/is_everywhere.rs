// https://codingbat.com/prob/p110222
pub fn is_everywhere<T: AsRef<[i32]>>(nums: T, val: i32) -> bool {
    nums.as_ref().windows(2).all(|w| w[0] == val || w[1] == val)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_everywhere() {
        assert_eq!(is_everywhere([1, 2, 1, 3], 1), true);
        assert_eq!(is_everywhere(&[1, 2, 1, 3], 2), false);
        assert_eq!(is_everywhere(vec![1, 2, 1, 3, 4], 1), false);
    }
}
