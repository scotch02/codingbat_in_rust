// https://codingbat.com/prob/p168295
pub fn split_helper(offset: usize, nums: &[i32], first: i32, second: i32) -> bool {
    if offset == nums.len() {
        first == second
    } else {
        let current = nums[offset];
        if current % 5 == 0 {
            split_helper(offset + 1, nums, first + current, second)
        } else if current % 3 == 0 {
            split_helper(offset + 1, nums, first, second + current)
        } else {
            split_helper(offset + 1, nums, first + current, second)
                || split_helper(offset + 1, nums, first, second + current)
        }
    }
}

pub fn split53(nums: &[i32]) -> bool {
    split_helper(0, nums, 0, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split53() {
        assert_eq!(split53(&[1, 1]), true);
        assert_eq!(split53(&[1, 1, 1]), false);
        assert_eq!(split53(&[2, 4, 2]), true);
    }
}
