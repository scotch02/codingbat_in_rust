// https://codingbat.com/prob/p135988
pub fn array11_tail(count: &mut usize, nums: &[i32], idx: usize) {
    if nums.len() <= idx {
        return;
    }

    if nums[idx] == 11 {
        *count += 1;
    }

    array11_tail(count, nums, idx + 1)
}

pub fn array11(nums: &[i32], idx: usize) -> usize {
    let mut count = 0;
    array11_tail(&mut count, nums, idx);
    count
}

// fn array11_tail(count: &mut usize, nums: &[i32]) {
//     if nums.is_empty() {
//         return
//     }
//
//     if nums[0] == 11 {
//         *count += 1;
//     }
//
//     array11_tail(count, &nums[1..])
// }
//
// fn array11(nums: &[i32], idx: usize) -> usize {
//     let mut count = 0;
//     array11_tail(&mut count, &nums[idx..]);
//     count
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_array11() {
        assert_eq!(array11(&[1, 2, 11], 0), 1);
        assert_eq!(array11(&[11, 11], 0), 2);
        assert_eq!(array11(&[1, 2, 3, 4], 0), 0);
    }
}
