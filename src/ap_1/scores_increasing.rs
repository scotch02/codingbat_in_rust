// https://codingbat.com/prob/p146974
pub fn scores_increasing(arr: &[i32]) -> bool {
    let mut prev = i32::MIN;

    for i in arr {
        if prev > *i {
            return false;
        }
        prev = *i;
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scores_increasing() {
        assert_eq!(scores_increasing(&[1, 3, 4]), true);
        assert_eq!(scores_increasing(&[1, 3, 2]), false);
        assert_eq!(scores_increasing(&[1, 1, 4]), true);
    }
}
