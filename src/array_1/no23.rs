// https://codingbat.com/prob/p175689
pub fn no23(nums: [i32; 2]) -> bool {
    nums.iter().all(|&x| x != 2 && x != 3)
}

// fn no23(nums: [i32; 2]) -> bool {
//     !nums.contains(&2) && !nums.contains(&3)
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no23() {
        assert_eq!(no23([4, 5]), true);
        assert_eq!(no23([4, 2]), false);
        assert_eq!(no23([3, 5]), false);
    }
}
