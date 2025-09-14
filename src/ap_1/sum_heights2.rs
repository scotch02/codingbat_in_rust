// https://codingbat.com/prob/p157900
pub fn sum_heights2(heights: &[u32], start: usize, end: usize) -> u32 {
    let mut sum = 0;
    for idx in start..end {
        sum += if heights[idx] > heights[idx + 1] {
            heights[idx] - heights[idx + 1]
        } else {
            (heights[idx + 1] - heights[idx]) * 2
        }
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sum_heights2() {
        assert_eq!(sum_heights2(&[5, 3, 6, 7, 2], 2, 4), 7);
        assert_eq!(sum_heights2(&[5, 3, 6, 7, 2], 0, 1), 2);
        assert_eq!(sum_heights2(&[5, 3, 6, 7, 2], 0, 4), 15);
    }
}
