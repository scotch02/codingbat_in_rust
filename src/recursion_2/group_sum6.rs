// https://codingbat.com/prob/p199368
pub fn group_sum6(start: usize, nums: &[i32], target: i32) -> bool {
    if start == nums.len() {
        target == 0
    } else {
        let current = nums[start];
        let new_start = start + 1;

        if current == 6 {
            group_sum6(new_start, nums, target - current)
        } else {
            group_sum6(new_start, nums, target - current) || group_sum6(new_start, nums, target)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_group_sum6() {
        assert_eq!(group_sum6(0, &[2, 4, 8], 10), true);
        assert_eq!(group_sum6(0, &[2, 4, 8], 14), true);
        assert_eq!(group_sum6(0, &[2, 4, 8], 9), false);
        assert_eq!(group_sum6(0, &[5, 6, 2], 8), true);
        assert_eq!(group_sum6(0, &[5, 6, 2], 9), false);
        assert_eq!(group_sum6(0, &[5, 6, 2], 7), false);
    }
}
