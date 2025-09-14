// https://codingbat.com/prob/p136648
pub fn no14<T: AsRef<[i32]>>(nums: T) -> bool {
    let mut contains_1 = false;
    let mut contains_4 = false;

    for n in nums.as_ref() {
        match n {
            1 => contains_1 = true,
            4 => contains_4 = true,
            _ => {}
        }

        if contains_1 && contains_4 {
            return false;
        }
    }

    true
}

// fn no14<T: AsRef<[i32]>>(nums: T) -> bool {
//     !(
//         (nums.as_ref()
//             .iter()
//             .copied()
//             .any(|n| n == 1))
//         &&
//         (nums.as_ref()
//             .iter()
//             .copied()
//             .any(|n| n == 4))
//     )
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no14() {
        assert_eq!(no14([1, 2, 3]), true);
        assert_eq!(no14(&[1, 2, 3, 4]), false);
        assert_eq!(no14(vec![2, 3, 4]), true);
    }
}
