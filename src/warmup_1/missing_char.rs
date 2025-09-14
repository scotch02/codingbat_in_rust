// https://codingbat.com/prob/p190570
pub fn missing_char(s: &str, n: usize) -> String {
    let mut result = s.to_string();

    if let Some((i, _)) = s.char_indices().nth(n) {
        result.remove(i);
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_missing_char() {
        assert_eq!(missing_char("kitten", 1), "ktten");
        assert_eq!(missing_char("kitten", 0), "itten");
        assert_eq!(missing_char("kitten", 4), "kittn");
        assert_eq!(missing_char("👋k👋i👋t👋t👋e👋n", 0), "k👋i👋t👋t👋e👋n");
        assert_eq!(missing_char("👋k👋i👋t👋t👋e👋n", 1), "👋👋i👋t👋t👋e👋n");
        assert_eq!(missing_char("👋k👋i👋t👋t👋e👋n", 2), "👋ki👋t👋t👋e👋n");
    }
}
