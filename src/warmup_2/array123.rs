// https://codingbat.com/prob/p136041
pub fn array123<T: AsRef<[i32]>>(arr: T) -> bool {
    arr.as_ref()
        .windows(3)
        .any(|w| w[0] == 1 && w[1] == 2 && w[2] == 3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_array123() {
        assert_eq!(array123([1, 1, 2, 3, 1]), true);
        assert_eq!(array123(&[1, 1, 2, 4, 1]), false);
        assert_eq!(array123(vec![1, 1, 2, 1, 2, 3]), true);
    }
}
