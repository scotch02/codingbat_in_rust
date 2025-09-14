// https://codingbat.com/prob/p134174
pub fn copy_evens(nums: &[u32], count: usize) -> Vec<u32> {
    nums.iter()
        .copied()
        .filter(|n| *n % 2 == 0)
        .take(count)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_copy_evens() {
        assert_eq!(copy_evens(&[3, 2, 4, 5, 8], 2), vec![2, 4]);
        assert_eq!(copy_evens(&[3, 2, 4, 5, 8], 3), vec![2, 4, 8]);
        assert_eq!(copy_evens(&[6, 1, 2, 4, 5, 8], 3), vec![6, 2, 4]);
    }
}
