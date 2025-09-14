// https://codingbat.com/prob/p173469
pub fn array220(nums: &[i32], idx: usize) -> bool {
    idx + 1 < nums.len() && (nums[idx + 1] == nums[idx] * 10 || array220(nums, idx + 1))
}

// fn array220(nums: &[i32], idx: usize) -> bool {
//     if idx + 1 >= nums.len() {
//         return false
//     }
//
//     if nums[idx + 1] == nums[idx] * 10 {
//         return true
//     }
//
//     array220(nums, idx + 1)
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_array220() {
        assert_eq!(array220(&[1, 2, 20], 0), true);
        assert_eq!(array220(&[3, 30], 0), true);
        assert_eq!(array220(&[3], 0), false);
    }
}

// fn main() {
//     let nums = [1, 2, 20];
//     let nums_ref = &nums;
//     println!("{}", array220(nums_ref, 0)); //true
// }
