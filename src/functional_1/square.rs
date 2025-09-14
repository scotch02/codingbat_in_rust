// https://codingbat.com/prob/p139586
pub fn square(nums: &[i32]) -> Vec<i32> {
    nums.iter().map(|i| i * i).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_square() {
        assert_eq!(square(&[1, 2, 3]), vec![1, 4, 9]);
        assert_eq!(square(&[6, 8, -6, -8, 1]), vec![36, 64, 36, 64, 1]);
        assert_eq!(square(&[]), vec![]);
    }
}
