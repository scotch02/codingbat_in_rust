// https://codingbat.com/prob/p152194
pub fn right_digit(nums: &[i32]) -> Vec<i32> {
    nums.iter().map(|x| x % 10).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_right_digit() {
        assert_eq!(right_digit(&[1, 22, 93]), vec![1, 2, 3]);
        assert_eq!(right_digit(&[16, 8, 886, 8, 1]), vec![6, 8, 6, 8, 1]);
        assert_eq!(right_digit(&[10, 0]), vec![0, 0]);
    }
}
