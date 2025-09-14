// https://codingbat.com/prob/p137274
pub fn no_teen(nums: &[u32]) -> Vec<u32> {
    nums.iter()
        .copied()
        .filter(|n| !(13..20).contains(n))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_teen() {
        assert_eq!(no_teen(&[12, 13, 19, 20]), vec![12, 20]);
        assert_eq!(no_teen(&[1, 14, 1]), vec![1, 1]);
        assert_eq!(no_teen(&[15]), vec![]);
    }
}
