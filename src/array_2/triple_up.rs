// https://codingbat.com/prob/p137874
pub fn triple_up<T: AsRef<[i32]>>(nums: T) -> bool {
    nums.as_ref()
        .windows(3)
        .any(|w| w[1] == w[0] + 1 && w[2] == w[1] + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_triple_up() {
        assert_eq!(triple_up([1, 4, 5, 6, 2]), true);
        assert_eq!(triple_up(&[1, 2, 3]), true);
        assert_eq!(triple_up(vec![1, 2, 4]), false);
    }
}
