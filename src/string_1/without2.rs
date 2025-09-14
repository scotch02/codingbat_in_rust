// https://codingbat.com/prob/p142247
pub fn without2(s: &str) -> &str {
    let prefix_len = s.chars().take(2).map(|ch| ch.len_utf8()).sum();

    let postfix_start = s.len() - prefix_len;

    if !s.is_char_boundary(postfix_start) {
        return s;
    }

    if s[..prefix_len] != s[postfix_start..] {
        return s;
    }

    &s[prefix_len..]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_without2() {
        assert_eq!(without2("HelloHe"), "lloHe");
        assert_eq!(without2("HelloHi"), "HelloHi");
        assert_eq!(without2("Hi"), "");
    }
}
