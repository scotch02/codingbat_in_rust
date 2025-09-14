// https://codingbat.com/prob/p179487
pub fn scores100(arr: &[i32]) -> bool {
    arr.windows(2).any(|w| w[0] == 100 && w[1] == 100)
}

// fn scores100(arr: &[i32]) -> bool {
//     let mut prev = i32::MIN;
//
//     for i in arr {
//         if prev == 100 && *i == 100 {
//             return true;
//         }
//         prev = *i;
//     }
//
//     false
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scores100() {
        assert_eq!(scores100(&[1, 100, 100]), true);
        assert_eq!(scores100(&[1, 100, 99, 100]), false);
        assert_eq!(scores100(&[100, 1, 100, 100]), true);
    }
}
