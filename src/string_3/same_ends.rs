// https://codingbat.com/prob/p131516
pub fn same_ends(s: &str) -> &str {
    let chars = s.chars().collect::<Vec<char>>();
    let len = chars.len();

    let mut result = 0;

    for i in 1..=len / 2 {
        if chars[0..i] == chars[(len - i)..len] {
            result = result.max(i);
        }
    }

    let byte_len = chars.iter().take(result).map(|ch| ch.len_utf8()).sum();

    &s[..byte_len]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_same_ends() {
        assert_eq!(same_ends("abXYab"), "ab");
        assert_eq!(same_ends("xx"), "x");
        assert_eq!(same_ends("xxx"), "x");
    }
}
