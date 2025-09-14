// https://codingbat.com/prob/p194525
pub fn lucky13<T: AsRef<[i32]>>(nums: T) -> bool {
    !nums.as_ref().iter().any(|n| *n == 1 || *n == 3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lucky13() {
        assert_eq!(lucky13([0, 2, 4]), true);
        assert_eq!(lucky13(&[1, 2, 3]), false);
        assert_eq!(lucky13(vec![1, 2, 4]), false);
    }
}
