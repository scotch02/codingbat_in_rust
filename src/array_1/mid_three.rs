// https://codingbat.com/prob/p155713
pub fn mid_three(nums: &[i32]) -> [i32; 3] {
    let mid = nums.len() / 2;
    [nums[mid - 1], nums[mid], nums[mid + 1]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mid_three() {
        assert_eq!(mid_three(&[1, 2, 3, 4, 5]), [2, 3, 4]);
        assert_eq!(mid_three(&[8, 6, 7, 5, 3, 0, 9]), [7, 5, 3]);
        assert_eq!(mid_three(&[1, 2, 3]), [1, 2, 3]);
    }
}
