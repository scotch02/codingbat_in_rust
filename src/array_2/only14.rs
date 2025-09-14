// https://codingbat.com/prob/p186672
pub fn only14<T: AsRef<[i32]>>(nums: T) -> bool {
    nums.as_ref().iter().copied().all(|n| n == 1 || n == 4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_only14() {
        assert_eq!(only14([1, 4, 1, 4]), true);
        assert_eq!(only14(&[1, 4, 2, 4]), false);
        assert_eq!(only14(vec![1, 1]), true);
    }
}
