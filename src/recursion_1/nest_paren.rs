// https://codingbat.com/prob/p183174
use std::str::Chars;

pub fn nest_paren(s: &str) -> bool {
    fn do_nest_paren(chars: &mut Chars, depth: i32) -> bool {
        match chars.next() {
            Some('(') => do_nest_paren(chars, depth + 1),
            Some(')') => {
                if depth <= 0 {
                    return false;
                }
                do_nest_paren(chars, depth - 1)
            }
            Some(_) => do_nest_paren(chars, depth),
            _ => depth == 0,
        }
    }

    let mut chars = s.chars();
    do_nest_paren(&mut chars, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_nest_paren() {
        assert_eq!(nest_paren("()"), true);
        assert_eq!(nest_paren("(())"), true);
        assert_eq!(nest_paren("((()))"), true);
        assert_eq!(nest_paren("(((x))"), false);
        assert_eq!(nest_paren(""), true);
        assert_eq!(nest_paren("((😃(😃))😃)"), true);
        assert_eq!(nest_paren("(((😃))"), false);
    }
}
