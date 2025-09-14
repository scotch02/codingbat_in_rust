// https://codingbat.com/prob/p118044
pub fn swap_ends(nums: &mut [i32]) -> &[i32] {
    let len = nums.len();
    if len > 1 {
        // let temp = nums[0];
        // nums[0] = nums[len - 1];
        // nums[len - 1] = temp;
        nums.swap(0, len - 1);
    }
    nums
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_swap_ends() {
        assert_eq!(swap_ends(&mut [1, 2, 3, 4]), &[4, 2, 3, 1]);
        assert_eq!(swap_ends(&mut [1, 2, 3]), &[3, 2, 1]);
        assert_eq!(swap_ends(&mut [8, 6, 7, 9, 5]), &[5, 6, 7, 9, 8]);
    }
}
