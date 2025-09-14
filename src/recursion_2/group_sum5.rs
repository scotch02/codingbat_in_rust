// https://codingbat.com/prob/p138907
pub fn group_sum5(start: usize, nums: &[i32], target: i32) -> bool {
    if start >= nums.len() {
        return target == 0;
    }

    let current = nums[start];
    let mut new_start = start + 1;

    if current % 5 == 0 {
        if let Some(1) = nums.get(start + 1) {
            new_start += 1;
        }
        group_sum5(new_start, nums, target - current)
    } else {
        group_sum5(new_start, nums, target - current) || group_sum5(new_start, nums, target)
    }
}

// fn group_sum5(start: usize, nums: &[i32], target: i32) -> bool {
//     if start >= nums.len() {
//         target == 0
//     } else {
//         let current = nums[start];
//         let new_target = target - current;
//         let common_new_start = start + 1;
//         if current % 5 == 0 {
//             if let Some(1) = nums.get(start + 1) {
//                 let special_new_start = start + 2;
//                 group_sum5(special_new_start, nums, new_target)
//             } else {
//                 group_sum5(common_new_start, nums, new_target)
//             }
//         } else {
//             group_sum5(common_new_start, nums, new_target) ||
//                 group_sum5(common_new_start, nums, target)
//         }
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_group_sum5() {
        assert_eq!(group_sum5(0, &[2, 5, 10, 4], 19), true);
        assert_eq!(group_sum5(0, &[2, 5, 10, 4], 17), true);
        assert_eq!(group_sum5(0, &[2, 5, 10, 4], 12), false);
    }
}
