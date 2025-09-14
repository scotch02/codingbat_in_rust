// https://codingbat.com/prob/p184031
pub fn array_count9<T: AsRef<[i32]>>(arr: T) -> usize {
    arr.as_ref().iter().copied().filter(|n| *n == 9).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_array_count9() {
        assert_eq!(array_count9([1, 2, 9]), 1);
        assert_eq!(array_count9(&[1, 9, 9]), 2);
        assert_eq!(array_count9(vec![1, 9, 9, 3, 9]), 3);
    }
}
