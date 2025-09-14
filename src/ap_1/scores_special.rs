// https://codingbat.com/prob/p140485
pub fn max_special(arr: &[u32]) -> u32 {
    arr.iter()
        .copied()
        .filter(|n| n % 10 == 0)
        .max()
        .unwrap_or(0)
}

pub fn scores_special(a: &[u32], b: &[u32]) -> u32 {
    max_special(a) + max_special(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scores_special() {
        assert_eq!(scores_special(&[12, 10, 4], &[2, 20, 30]), 40);
        assert_eq!(scores_special(&[20, 10, 4], &[2, 20, 10]), 40);
        assert_eq!(scores_special(&[12, 11, 4], &[2, 20, 31]), 20);
    }
}
