// https://codingbat.com/prob/p124510
pub fn no9(nums: &[u32]) -> Vec<u32> {
    nums.iter().copied().filter(|n| *n % 10 != 9).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no9() {
        assert_eq!(no9(&[1, 2, 19]), vec![1, 2]);
        assert_eq!(no9(&[9, 19, 29, 3]), vec![3]);
        assert_eq!(no9(&[1, 2, 3]), vec![1, 2, 3]);
    }
}
