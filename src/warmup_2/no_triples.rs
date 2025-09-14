// https://codingbat.com/prob/p170221
pub fn no_triples<T: AsRef<[i32]>>(arr: T) -> bool {
    !arr.as_ref()
        .windows(3)
        .any(|w| w[0] == w[1] && w[1] == w[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_triples() {
        assert_eq!(no_triples([1, 1, 2, 2, 1]), true);
        assert_eq!(no_triples([1, 1, 2, 2, 2, 1]), false);
        assert_eq!(no_triples([1, 1, 1, 2, 2, 2, 1]), false);
    }
}
