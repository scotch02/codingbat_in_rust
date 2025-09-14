// https://codingbat.com/prob/p101230
pub fn make_ends(nums: &[i32]) -> [i32; 2] {
    [nums[0], nums[nums.len() - 1]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_make_ends() {
        assert_eq!(make_ends(&[1, 2, 3]), [1, 3]);
        assert_eq!(make_ends(&[1, 2, 3, 4]), [1, 4]);
        assert_eq!(make_ends(&[7, 4, 6, 2]), [7, 2]);
    }
}
