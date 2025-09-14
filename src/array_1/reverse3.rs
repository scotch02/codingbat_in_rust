// https://codingbat.com/prob/p112409
pub fn reverse3(nums: [i32; 3]) -> [i32; 3] {
    //[nums[2], nums[1], nums[0]]

    let mut result = nums;
    //(&mut result[..]).reverse();
    result.reverse();
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reverse3() {
        assert_eq!(reverse3([1, 2, 3]), [3, 2, 1]);
        assert_eq!(reverse3([5, 11, 9]), [9, 11, 5]);
        assert_eq!(reverse3([7, 0, 0]), [0, 0, 7]);
    }
}
