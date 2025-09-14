// https://codingbat.com/prob/p104029
use std::iter::Peekable;
/// Given a string, return recursively a "cleaned" string where adjacent chars that are the same
/// have been reduced to a single char. So "yyzzza" yields "yza".
use std::str::Chars;

pub fn string_clean_tail(result: &mut String, chars: &mut Peekable<Chars>, current: char) {
    if let Some(ch) = chars.next() {
        if ch == current {
            string_clean_tail(result, chars, current)
        } else {
            result.push(ch);
            string_clean_tail(result, chars, ch)
        }
    }
}

pub fn string_clean(s: &str) -> String {
    let mut chars = s.chars().peekable();
    let mut result = String::new();

    if let Some(ch) = chars.next() {
        result.push(ch);
        string_clean_tail(&mut result, &mut chars, ch);
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_clean() {
        assert_eq!(string_clean("yyzzza"), "yza");
        assert_eq!(string_clean("abbbcdd"), "abcd");
        assert_eq!(string_clean("Hello"), "Helo");
        assert_eq!(string_clean(""), "");
        assert_eq!(string_clean("yy😃😃😃a"), "y😃a");
        assert_eq!(string_clean("😃bbbcdd"), "😃bcd");
        assert_eq!(string_clean("Hell😃"), "Hel😃");
    }
}
