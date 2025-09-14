// https://codingbat.com/prob/p168357
pub fn has77<T: AsRef<[i32]>>(nums: T) -> bool {
    let s = nums.as_ref();
    let has_adjacent = s.windows(2).any(|w| w[0] == 7 && w[1] == 7);
    let has_separated = s.windows(3).any(|w| w[0] == 7 && w[2] == 7);
    has_adjacent || has_separated
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_has77() {
        assert_eq!(has77(vec![1, 7, 7]), true);
        assert_eq!(has77([1, 7, 1, 7]), true);
        assert_eq!(has77(&[1, 7, 1, 1, 7]), false);
        assert_eq!(has77(&[7, 7]), true);
        assert_eq!(has77(&[7]), false);
        assert_eq!(has77(&[]), false);
    }
}
