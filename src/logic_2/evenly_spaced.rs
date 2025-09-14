// https://codingbat.com/prob/p198700
pub fn evenly_spaced(a: i32, b: i32, c: i32) -> bool {
    let mut nums = [a, b, c];
    nums.sort();
    nums[1] - nums[0] == nums[2] - nums[1]
}

// fn evenly_spaced(a: i32, b: i32, c: i32) -> bool {
//     let ab_distance = (a - b).abs();
//     let ac_distance = (a - c).abs();
//     let bc_distance = (b - c).abs();
//
//     let max_distance = ab_distance.max(ac_distance.max(bc_distance));
//
//     if max_distance == ab_distance {
//         ac_distance == bc_distance
//     } else if max_distance == ac_distance {
//         ab_distance == bc_distance
//     } else {
//         ab_distance == ac_distance
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evenly_spaced() {
        assert_eq!(evenly_spaced(2, 4, 6), true);
        assert_eq!(evenly_spaced(4, 6, 2), true);
        assert_eq!(evenly_spaced(4, 6, 3), false);
    }
}
