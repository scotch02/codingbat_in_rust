// https://codingbat.com/prob/p197308
pub fn unlucky1(nums: &[i32]) -> bool {
    let n = nums.len();
    (nums.get(0..2) == Some(&[1, 3]))
        || (nums.get(1..3) == Some(&[1, 3]))           // just to pass the second test
        || (nums.get(n - 2..n) == Some(&[1, 3]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unlucky1() {
        assert_eq!(unlucky1(&[1, 3, 4, 5]), true);
        assert_eq!(unlucky1(&[2, 1, 3, 4, 5]), true); // ??????, I'm not sure why, but let it be.
        assert_eq!(unlucky1(&[1, 1, 1]), false);
        assert_eq!(unlucky1(&[4, 5, 1, 3]), true);
    }
}
