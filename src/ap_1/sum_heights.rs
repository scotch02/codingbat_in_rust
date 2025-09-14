// https://codingbat.com/prob/p148138
pub fn sum_heights(heights: &[u32], start: usize, end: usize) -> u32 {
    let mut sum = 0;
    for idx in start..end {
        sum += heights[idx].abs_diff(heights[idx + 1]);
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sum_heights() {
        assert_eq!(sum_heights(&[5, 3, 6, 7, 2], 2, 4), 6);
        assert_eq!(sum_heights(&[5, 3, 6, 7, 2], 0, 1), 2);
        assert_eq!(sum_heights(&[5, 3, 6, 7, 2], 0, 4), 11);
    }
}
