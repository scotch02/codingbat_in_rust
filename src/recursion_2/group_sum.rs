// https://codingbat.com/prob/p145416
pub fn group_sum(start: usize, nums: &[i32], target: i32) -> bool {
    // if start == nums.len() {
    //     return false;
    // }

    // if target == 0 {
    //     return true;
    // }

    if start == nums.len() {
        return target == 0;
    }

    // if group_sum(start + 1, nums, target - nums[start]) {
    //     return true;
    // } else {
    //     return group_sum(start + 1, nums, target);
    // }

    group_sum(start + 1, nums, target - nums[start]) || group_sum(start + 1, nums, target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_group_sum() {
        assert_eq!(group_sum(0, &[2, 4, 8], 10), true);
        assert_eq!(group_sum(0, &[2, 4, 8], 14), true);
        assert_eq!(group_sum(0, &[2, 4, 8], 9), false);
    }
}
