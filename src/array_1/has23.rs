// https://codingbat.com/prob/p171022
pub fn has23(nums: [i32; 2]) -> bool {
    nums.contains(&2) || nums.contains(&3)
}

// fn has23(nums: [i32; 2]) -> bool {
//     nums[0] == 2 || nums[0] == 3 || nums[1] == 2 || nums[1] == 3
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_has23() {
        assert_eq!(has23([2, 5]), true);
        assert_eq!(has23([4, 3]), true);
        assert_eq!(has23([4, 5]), false);
    }
}
