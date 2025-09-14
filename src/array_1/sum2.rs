// https://codingbat.com/prob/p190968
pub fn sum2(nums: &[i32]) -> i32 {
    nums.iter().take(2).sum()
}

// fn sum2(nums: &[i32]) -> i32 {
//     let mut result = 0;
//     let n = std::cmp::min(2, nums.len());
//     for idx in 0..n {
//         result += nums[idx];
//     }
//     result
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sum2() {
        assert_eq!(sum2(&[1, 2, 3]), 3);
        assert_eq!(sum2(&[1, 1]), 2);
        assert_eq!(sum2(&[1, 1, 1, 1]), 2);
    }
}
