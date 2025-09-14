// https://codingbat.com/prob/p169605
pub fn group_no_adj(start: usize, nums: &[i32], target: i32) -> bool {
    if start >= nums.len() {
        target == 0
    } else {
        group_no_adj(start + 2, nums, target - nums[start]) || group_no_adj(start + 1, nums, target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_group_no_adj() {
        assert_eq!(group_no_adj(0, &[2, 5, 10, 4], 12), true);
        assert_eq!(group_no_adj(0, &[2, 5, 10, 4], 14), false);
        assert_eq!(group_no_adj(0, &[2, 5, 10, 4], 7), false);
    }
}
