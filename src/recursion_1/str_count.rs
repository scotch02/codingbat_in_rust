// https://codingbat.com/prob/p186177
pub fn str_count(s: &str, sub: &str) -> usize {
    if s.len() < sub.len() {
        return 0;
    }

    if let Some(rest) = s.strip_prefix(sub) {
        1 + str_count(rest, sub)
    } else {
        str_count(&s[1..], sub)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_str_count() {
        assert_eq!(str_count("catcowcat", "cat"), 2);
        assert_eq!(str_count("catcowcat", "cow"), 1);
        assert_eq!(str_count("catcowcat", "dog"), 0);
        assert_eq!(str_count("😃abc😃abc😃", "😃abc"), 2);
    }
}
