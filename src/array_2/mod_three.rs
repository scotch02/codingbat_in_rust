// https://codingbat.com/prob/p159979
pub fn mod_three<T: AsRef<[i32]>>(nums: T) -> bool {
    nums.as_ref()
        .windows(3)
        .any(|w| matches!([w[0] % 2, w[1] % 2, w[2] % 2], [1, 1, 1] | [0, 0, 0]))
}

// fn mod_three<T: AsRef<[i32]>>(nums: T) -> bool {
//     nums.as_ref().windows(3)
//         .any(|w| {
//             let remainders = [w[0] % 2, w[1] % 2, w[2] % 2];
//             if remainders == [1, 1, 1] || remainders == [0, 0, 0] {
//                 return true
//             }
//             false
//         })
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mod_three() {
        assert_eq!(mod_three(&[2, 1, 3, 5]), true);
        assert_eq!(mod_three([2, 1, 2, 5]), false);
        assert_eq!(mod_three(vec![2, 4, 2, 5]), true);
    }
}
