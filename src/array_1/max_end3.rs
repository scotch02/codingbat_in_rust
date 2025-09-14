// https://codingbat.com/prob/p146256
pub fn max_end3(nums: [i32; 3]) -> [i32; 3] {
    let max = std::cmp::max(nums[0], nums[2]);
    // [max, max, max]
    [max; 3]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_max_end3() {
        assert_eq!(max_end3([1, 2, 3]), [3, 3, 3]);
        assert_eq!(max_end3([11, 5, 9]), [11, 11, 11]);
        assert_eq!(max_end3([2, 11, 3]), [3, 3, 3]);
    }
}
