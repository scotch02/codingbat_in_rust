// https://codingbat.com/prob/p111327
pub fn sum67(nums: &[i32]) -> i32 {
    let mut skip = false;

    nums.iter()
        .copied()
        .filter(|&n| match n {
            6 => {
                skip = true;
                false
            }
            7 if skip => {
                skip = false;
                false
            }
            _ if !skip => true,
            _ => false,
        })
        .sum()
}

// fn sum67(nums: &[i32]) -> i32 {
//     let mut skip = false;
//
//     nums.iter().copied()
//         .filter(|&n| {
//             if n == 6 {
//                 skip = true;
//                 false
//             } else if n == 7 {
//                 if skip {
//                     skip = false;
//                     false
//                 } else {
//                     true
//                 }
//             } else if skip {
//                 false
//             } else {
//                 true
//             }
//         })
//         .sum()
// }
//
// fn sum67(nums: &[i32]) -> i32 {
//     let mut skip = false;
//     let mut sum = i32::default();
//
//     for &n in nums {
//         match n {
//             6 => skip = true,
//             7 if skip => skip = false,
//             num if !skip => sum += num,
//             _ => {}
//         }
//     }
//
//     sum
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sum67() {
        assert_eq!(sum67(&[1, 2, 2]), 5);
        assert_eq!(sum67(&[1, 2, 2, 6, 99, 99, 7]), 5);
        assert_eq!(sum67(&[1, 1, 6, 7, 2]), 4);
    }
}
