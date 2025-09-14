// https://codingbat.com/prob/p127384
pub fn sum13(nums: &[i32]) -> i32 {
    let mut sum = 0;
    let mut i = 0;

    while i < nums.len() {
        if nums[i] == 13 {
            i += 2;
        } else {
            sum += nums[i];
            i += 1;
        }
    }

    sum
}

// fn sum13(nums: &[i32]) -> i32 {
//     let mut sum = 0;
//     let mut skip_next = false;
//
//     for &n in nums {
//         if n == 13 {
//             skip_next = true;
//             continue;
//         }
//
//         if skip_next {
//             skip_next = false;
//             continue;
//         }
//
//         sum += n;
//     }
//
//     sum
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sum13() {
        assert_eq!(sum13(&[1, 2, 2, 1]), 6);
        assert_eq!(sum13(&[1, 1]), 2);
        assert_eq!(sum13(&[1, 2, 2, 1, 13]), 6);
    }
}
