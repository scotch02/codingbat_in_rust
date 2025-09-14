// https://codingbat.com/prob/p117665
pub fn doubling(nums: &[i32]) -> Vec<i32> {
    let result: Vec<i32> = nums.iter().map(|i| i * 2).collect();
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_doubling() {
        assert_eq!(doubling(&[1, 2, 3]), vec![2, 4, 6]);
        assert_eq!(doubling(&[6, 8, 6, 8, -1]), vec![12, 16, 12, 16, -2]);
        assert_eq!(doubling(&[]), vec![]);
    }
}
