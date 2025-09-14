// https://codingbat.com/prob/p185204
pub fn split_array_helper(offset: usize, nums: &[i32], first: i32, second: i32) -> bool {
    if offset == nums.len() {
        first == second
    } else {
        split_array_helper(offset + 1, nums, first + nums[offset], second)
            || split_array_helper(offset + 1, nums, first, second + nums[offset])
    }
}

pub fn split_array(nums: &[i32]) -> bool {
    split_array_helper(0, nums, 0, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_array() {
        assert_eq!(split_array(&[2, 2]), true);
        assert_eq!(split_array(&[2, 3]), false);
        assert_eq!(split_array(&[5, 2, 3]), true);
    }
}
