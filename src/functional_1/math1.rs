// https://codingbat.com/prob/p103869
pub fn math1(nums: &[i32]) -> Vec<i32> {
    nums.iter().map(|x| (x + 1) * 10).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_math1() {
        assert_eq!(math1(&[1, 2, 3]), vec![20, 30, 40]);
        assert_eq!(math1(&[6, 8, 6, 8, 1]), vec![70, 90, 70, 90, 20]);
        assert_eq!(math1(&[10]), vec![110]);
    }
}
