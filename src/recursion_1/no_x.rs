// https://codingbat.com/prob/p118230
use std::str::Chars;

pub fn no_x_tail(acc: &mut String, mut chars: Chars) {
    match chars.next() {
        Some('x') => no_x_tail(acc, chars),
        Some(ch) => {
            acc.push(ch);
            no_x_tail(acc, chars)
        }
        _ => (),
    }
}

pub fn no_x(s: &str) -> String {
    let mut result = String::new();
    let chars = s.chars();
    no_x_tail(&mut result, chars);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_x() {
        assert_eq!(no_x("xaxb"), "ab");
        assert_eq!(no_x("abc"), "abc");
        assert_eq!(no_x("xx"), "");
        assert_eq!(no_x("👍xax👍b"), "👍a👍b");
        assert_eq!(no_x("a👍bc"), "a👍bc");
        assert_eq!(no_x("👍x👍x👍"), "👍👍👍");
    }
}
