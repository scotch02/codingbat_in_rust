// https://codingbat.com/prob/p199612
pub fn sum28<T: AsRef<[i32]>>(nums: T) -> bool {
    nums.as_ref()
        .iter()
        .copied()
        .filter(|n| *n == 2)
        .sum::<i32>()
        == 8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sum28() {
        assert_eq!(sum28([2, 3, 2, 2, 4, 2]), true);
        assert_eq!(sum28(&[2, 3, 2, 2, 4, 2, 2]), false);
        assert_eq!(sum28(vec![1, 2, 3, 4]), false);
    }
}
