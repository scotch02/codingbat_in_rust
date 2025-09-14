// https://codingbat.com/prob/p136585
pub fn centered_average(nums: &[i32]) -> i32 {
    let mut min = i32::MAX;
    let mut max = i32::MIN;
    let mut sum = 0;

    for &n in nums {
        min = min.min(n);
        max = max.max(n);
        sum += n;
    }

    (sum - max - min) / ((nums.len() - 2) as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_centered_average() {
        assert_eq!(centered_average(&[1, 2, 3, 4, 100]), 3);
        assert_eq!(centered_average(&[1, 1, 5, 5, 10, 8, 7]), 5);
        assert_eq!(centered_average(&[-10, -4, -2, -4, -2, 0]), -3);
    }
}
