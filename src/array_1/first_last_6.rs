// https://codingbat.com/prob/p185685
pub fn first_last_6(nums: &[i32]) -> bool {
    nums.first() == Some(&6) || nums.last() == Some(&6)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_first_last_6() {
        assert_eq!(first_last_6(&[1, 2, 6]), true);
        assert_eq!(first_last_6(&[6, 1, 2, 3]), true);
        assert_eq!(first_last_6(&[13, 6, 1, 2, 3]), false);
    }
}
