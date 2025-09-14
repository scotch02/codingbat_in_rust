// https://codingbat.com/prob/p145365
pub fn double23(nums: &[i32]) -> bool {
    nums.len() == 2 && nums[0] == nums[1] && (nums[0] == 2 || nums[0] == 3)
}

// fn double23(nums: &[i32]) -> bool {
//     let mut count2 = 0;
//     let mut count3 = 0;
//     nums.iter().for_each(|x| {
//         if *x == 2 { count2 += 1 };
//         if *x == 3 { count3 += 1 };
//     });
//     count2 == 2 || count3 == 2
// }
//
// fn double23(nums: &[i32]) -> bool {
//     nums.iter().filter(|&&x| x == 2).count() == 2 || nums.iter().filter(|&&x| x == 3).count() == 2
// }
//
// fn double23(nums: &[i32]) -> bool {
//     let (count2, count3) = nums.iter().fold((0, 0), |(c2, c3), &x| {
//         (c2 + (x == 2) as i32, c3 + (x == 3) as i32)
//     });
//     count2 == 2 || count3 == 2
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_double23() {
        assert_eq!(double23(&[2, 2]), true);
        assert_eq!(double23(&[3, 3]), true);
        assert_eq!(double23(&[2, 3]), false);
    }
}
