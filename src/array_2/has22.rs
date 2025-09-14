// https://codingbat.com/prob/p121853
pub fn has22<T: AsRef<[i32]>>(nums: T) -> bool {
    nums.as_ref().windows(2).any(|w| w == [2, 2])
}

// fn has22<T: AsRef<[i32]>>(nums: T) -> bool {
//     for w in nums.as_ref().windows(2) {
//         if w[0] == 2 && w[1] == 2 {
//             return true
//         }
//     }
//     false
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_has22() {
        assert_eq!(has22([1, 2, 2]), true);
        assert_eq!(has22(&[1, 2, 1, 2]), false);
        assert_eq!(has22(vec![2, 1, 2]), false);
    }
}
