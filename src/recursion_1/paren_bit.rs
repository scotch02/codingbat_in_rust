// https://codingbat.com/prob/p137918
use std::str::Chars;

pub fn paren_bit(s: &str) -> String {
    fn do_paren_bit(result: &mut String, chars: &mut Chars, in_paren: bool) {
        match chars.next() {
            Some('(') => {
                result.push('(');
                do_paren_bit(result, chars, true)
            }
            Some(')') => {
                result.push(')');
            }
            Some(ch) => {
                if in_paren {
                    result.push(ch);
                }
                do_paren_bit(result, chars, in_paren)
            }
            _ => (),
        }
    }

    let mut chars = s.chars();
    let mut result = String::new();
    do_paren_bit(&mut result, &mut chars, false);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_paren_bit() {
        assert_eq!(paren_bit("xyz(abc)123"), "(abc)");
        assert_eq!(paren_bit("x(hello)"), "(hello)");
        assert_eq!(paren_bit("(xy)1"), "(xy)");
        assert_eq!(paren_bit(""), "");
        assert_eq!(paren_bit("x😃yz(ab😃c)1😃23"), "(ab😃c)");
        assert_eq!(paren_bit("😃(hello)"), "(hello)");
        assert_eq!(paren_bit("(😃xy)1"), "(😃xy)");
    }
}
