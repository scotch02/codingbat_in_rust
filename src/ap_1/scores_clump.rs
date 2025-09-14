// https://codingbat.com/prob/p194530
pub fn scores_clump(arr: &[i32]) -> bool {
    arr.windows(3).any(|w| w[2] - w[0] <= 2)
}

// fn scores_clump(arr: &[i32]) -> bool {
//     for idx in 1..arr.len().saturating_sub(1) {
//         if (arr[idx + 1] - arr[idx - 1]) <= 2 {
//             return true
//         }
//     }
//     false
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scores_clump() {
        assert_eq!(scores_clump(&[3, 4, 5]), true);
        assert_eq!(scores_clump(&[3, 4, 6]), false);
        assert_eq!(scores_clump(&[1, 3, 5, 5]), true);
    }
}
