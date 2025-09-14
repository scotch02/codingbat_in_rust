// https://codingbat.com/prob/p186031
pub fn array_front9<T: AsRef<[i32]>>(arr: T) -> bool {
    arr.as_ref().iter().take(4).any(|n| *n == 9)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_array_front9() {
        assert_eq!(array_front9([1, 2, 9, 3, 4]), true);
        assert_eq!(array_front9(&[1, 2, 3, 4, 9]), false);
        assert_eq!(array_front9(vec![1, 2, 3, 4, 5]), false);
    }
}
