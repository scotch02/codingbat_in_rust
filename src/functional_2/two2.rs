// https://codingbat.com/prob/p148198
pub fn two2(nums: &[u32]) -> Vec<u32> {
    nums.iter()
        .copied()
        .map(|n| n * 2)
        .filter(|n| n % 10 != 2)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_two2() {
        assert_eq!(two2(&[1, 2, 3]), vec![4, 6]);
        assert_eq!(two2(&[2, 6, 11]), vec![4]);
        assert_eq!(two2(&[0]), vec![0]);
    }
}
