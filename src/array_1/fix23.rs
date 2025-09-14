// https://codingbat.com/prob/p120347
pub fn fix23(mut nums: [i32; 3]) -> [i32; 3] {
    if nums[0] == 2 && nums[1] == 3 {
        nums[1] = 0;
    } else if nums[1] == 2 && nums[2] == 3 {
        nums[2] = 0;
    }
    nums
}

// fn fix23(mut nums: [i32; 3]) -> [i32; 3] {
//     for i in 0..2 {
//         if nums[i] == 2 && nums[i + 1] == 3 {
//             nums[i + 1] = 0;
//         }
//     }
//     nums
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fix23() {
        assert_eq!(fix23([1, 2, 3]), [1, 2, 0]);
        assert_eq!(fix23([2, 3, 5]), [2, 0, 5]);
        assert_eq!(fix23([1, 2, 1]), [1, 2, 1]);
    }
}
