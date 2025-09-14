// https://codingbat.com/prob/p171660
pub fn split_helper(offset: usize, nums: &[i32], first: i32, second: i32) -> bool {
    if offset == nums.len() {
        first % 10 == 0 && second % 2 == 1
    } else {
        split_helper(offset + 1, nums, first + nums[offset], second)
            || split_helper(offset + 1, nums, first, second + nums[offset])
    }
}

pub fn split_odd10(nums: &[i32]) -> bool {
    split_helper(0, nums, 0, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_odd10() {
        assert_eq!(split_odd10(&[5, 5, 5]), true);
        assert_eq!(split_odd10(&[5, 5, 6]), false);
        assert_eq!(split_odd10(&[5, 5, 6, 1]), true);
    }
}
