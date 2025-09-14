// https://codingbat.com/prob/p100246
pub fn pre4<T: AsRef<[i32]>>(nums: T) -> Vec<i32> {
    nums.as_ref()
        .iter()
        .copied()
        .take_while(|n| *n != 4)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pre4() {
        assert_eq!(pre4([1, 2, 4, 1]), vec![1, 2]);
        assert_eq!(pre4(&[3, 1, 4]), vec![3, 1]);
        assert_eq!(pre4(vec![1, 4, 4]), vec![1]);
    }
}
