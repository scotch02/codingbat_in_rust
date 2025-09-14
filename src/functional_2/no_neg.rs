// https://codingbat.com/prob/p103456
pub fn no_neg(nums: &[i32]) -> Vec<i32> {
    nums.iter().copied().filter(|n| *n >= 0).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_neg() {
        assert_eq!(no_neg(&[1, -2]), vec![1]);
        assert_eq!(no_neg(&[-3, -3, 3, 3]), vec![3, 3]);
        assert_eq!(no_neg(&[-1, -1, -1]), vec![]);
    }
}
