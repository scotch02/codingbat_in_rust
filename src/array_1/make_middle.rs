// https://codingbat.com/prob/p199519
pub fn make_middle(nums: &[i32]) -> [i32; 2] {
    let mid = nums.len() / 2;
    [nums[mid - 1], nums[mid]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_make_middle() {
        assert_eq!(make_middle(&[1, 2, 3, 4]), [2, 3]);
        assert_eq!(make_middle(&[7, 1, 2, 3, 4, 9]), [2, 3]);
        assert_eq!(make_middle(&[1, 2]), [1, 2]);
    }
}
