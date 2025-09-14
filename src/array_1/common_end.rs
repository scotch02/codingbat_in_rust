// https://codingbat.com/prob/p191991
pub fn common_end(a: &[i32], b: &[i32]) -> bool {
    a.first() == b.first() || a.last() == b.last()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_common_end() {
        assert_eq!(common_end(&[1, 2, 3], &[7, 3]), true);
        assert_eq!(common_end(&[1, 2, 3], &[7, 3, 2]), false);
        assert_eq!(common_end(&[1, 2, 3], &[1, 3]), true);
    }
}
