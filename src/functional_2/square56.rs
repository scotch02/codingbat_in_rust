// https://codingbat.com/prob/p132748
pub fn square56(nums: &[u32]) -> Vec<u32> {
    nums.iter()
        .copied()
        .map(|n| n * n + 10)
        .filter(|n| !matches!(n % 10, 5 | 6))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_square56() {
        assert_eq!(square56(&[3, 1, 4]), vec![19, 11]);
        assert_eq!(square56(&[1]), vec![11]);
        assert_eq!(square56(&[2]), vec![14]);
    }
}
