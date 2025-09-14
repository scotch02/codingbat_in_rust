// https://codingbat.com/prob/p185176
pub fn max_triple(nums: &[i32]) -> i32 {
    *[nums[0], nums[nums.len() / 2], nums[nums.len() - 1]]
        .iter()
        .max()
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_max_triple() {
        assert_eq!(max_triple(&[1, 2, 3]), 3);
        assert_eq!(max_triple(&[1, 5, 3]), 5);
        assert_eq!(max_triple(&[5, 2, 3]), 5);
    }
}
