// https://codingbat.com/prob/p130124
pub fn is_endy(n: &u32) -> bool {
    (0..=10).contains(n) || (90..=100).contains(n)
}

pub fn copy_endy(nums: &[u32], count: usize) -> Vec<u32> {
    // let is_endy = |n: &u32| -> bool { (0..=10).contains(n) || (90..=100).contains(n) };

    nums.iter().copied().filter(is_endy).take(count).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_copy_endy() {
        assert_eq!(copy_endy(&[9, 11, 90, 22, 6], 2), vec![9, 90]);
        assert_eq!(copy_endy(&[9, 11, 90, 22, 6], 3), vec![9, 90, 6]);
        assert_eq!(copy_endy(&[12, 1, 1, 13, 0, 20], 2), vec![1, 1]);
    }
}
