// https://codingbat.com/prob/p162010
pub fn count_evens(nums: &[i32]) -> usize {
    nums.iter().filter(|&&n| n % 2 == 0).count()
}

// fn count_evens(nums: &[i32]) -> usize {
//     let mut result = 0;
//     for n in nums {
//         result += (n % 2 == 0) as usize;
//     }
//     result
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_evens() {
        assert_eq!(count_evens(&[2, 1, 2, 3, 4]), 3);
        assert_eq!(count_evens(&[2, 2, 0]), 3);
        assert_eq!(count_evens(&[1, 3, 5]), 0);
    }
}
