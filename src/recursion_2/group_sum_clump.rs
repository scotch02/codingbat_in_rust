// https://codingbat.com/prob/p105136
pub fn group_sum_clump(start: usize, nums: &[i32], target: i32) -> bool {
    if start == nums.len() {
        return target == 0;
    }

    let mut clump_len = 1;
    for idx in (start + 1)..nums.len() {
        if nums[start] == nums[idx] {
            clump_len += 1;
        } else {
            break;
        }
    }

    group_sum_clump(
        start + clump_len,
        nums,
        target - nums[start] * (clump_len as i32),
    ) || group_sum_clump(start + clump_len, nums, target)
}

#[cfg(test)]
mod tests {
    use super::group_sum_clump;

    #[test]
    fn test_group_sum_clump() {
        assert_eq!(group_sum_clump(0, &[2, 4, 8], 10), true);
        assert_eq!(group_sum_clump(0, &[1, 2, 4, 8, 1], 14), true);
        assert_eq!(group_sum_clump(0, &[2, 4, 4, 8], 14), false);
    }
}
