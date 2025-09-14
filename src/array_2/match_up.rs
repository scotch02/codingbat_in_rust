// https://codingbat.com/prob/p136254
use std::iter::zip;
pub fn match_up<T1: AsRef<[i32]>, T2: AsRef<[i32]>>(nums1: T1, nums2: T2) -> usize {
    //nums1.as_ref().iter().zip(nums2.as_ref().iter())
    //Iterator::zip(nums1.as_ref().iter(), nums2.as_ref().iter())
    zip(nums1.as_ref().iter(), nums2.as_ref().iter())
        .filter(|(n1, n2)| n1 != n2 && (*n1 - *n2).abs() <= 2)
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_match_up() {
        assert_eq!(match_up(vec![1, 2, 3], [2, 3, 10]), 2);
        assert_eq!(match_up([1, 2, 3], &[2, 3, 5]), 3);
        assert_eq!(match_up(&[1, 2, 3], vec![2, 3, 3]), 2);
    }
}
