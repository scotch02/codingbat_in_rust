// https://codingbat.com/prob/p196640
pub fn big_diff(nums: &[i32]) -> i32 {
    let (min, max) = nums
        .iter()
        .copied()
        .fold((i32::MAX, i32::MIN), |(min, max), n| {
            (min.min(n), max.max(n))
        });
    max - min
}

// fn big_diff(nums: &[i32]) -> i32 {
//     let mut min_n = i32::MAX;
//     let mut max_n = i32::MIN;
//     for n in nums {
//         min_n = min_n.min(*n);
//         max_n = max_n.max(*n);
//     }
//     max_n - min_n
// }
//
// fn big_diff(nums: &[i32]) -> i32 {
//     let (min, max) = nums.iter().fold((i32::MAX, i32::MIN), |acc, n| {
//         (acc.0.min(*n), acc.1.max(*n))
//     });
//     max - min
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_big_diff() {
        assert_eq!(big_diff(&[10, 3, 5, 6]), 7);
        assert_eq!(big_diff(&[7, 2, 10, 9]), 8);
        assert_eq!(big_diff(&[2, 10, 7, 2]), 8);
    }
}
