// https://codingbat.com/prob/p118976
pub fn same_first_last(nums: &[i32]) -> bool {
    !nums.is_empty() && nums.first() == nums.last()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_same_first_last() {
        assert_eq!(same_first_last(&[1, 2, 3]), false);
        assert_eq!(same_first_last(&[1, 2, 3, 1]), true);
        assert_eq!(same_first_last(&[1, 2, 1]), true);
    }
}
