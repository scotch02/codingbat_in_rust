// https://codingbat.com/prob/p174254
pub fn without_end2(s: &str) -> String {
    let mut chars = s.chars();

    // let mut first_char_len = 0;
    // if let Some(ch) = chars.next() {
    //     first_char_len = ch.len_utf8();
    // }

    let first_char_len = chars.next().map_or(0, |c| c.len_utf8());

    // let mut last_char_len = 0;
    // if let Some(ch) = chars.next_back() {
    //     last_char_len = ch.len_utf8();
    // }

    let last_char_len = chars.next_back().map_or(0, |c| c.len_utf8());

    let len = s.len();

    let mut result = String::with_capacity(len - first_char_len - last_char_len);
    result.push_str(&s[first_char_len..(len - last_char_len)]);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_without_end2() {
        assert_eq!(without_end2("Hello"), "ell");
        assert_eq!(without_end2("abc"), "b");
        assert_eq!(without_end2("ab"), "");
    }
}
