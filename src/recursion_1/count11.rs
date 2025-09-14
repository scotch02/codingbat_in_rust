// https://codingbat.com/prob/p167015
use std::iter::Peekable;
use std::str::Chars;

pub fn count11_tail(result: usize, chars: &mut Peekable<Chars>) -> usize {
    match (chars.next(), chars.peek()) {
        (Some('1'), Some('1')) => {
            chars.next();
            count11_tail(result + 1, chars)
        }
        (Some(_), Some(_)) => count11_tail(result, chars),
        _ => result,
    }
}

pub fn count11(s: &str) -> usize {
    let mut chars = s.chars().peekable();
    count11_tail(0, &mut chars)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count11() {
        assert_eq!(count11("11abc11"), 2);
        assert_eq!(count11("abc11x11x11"), 3);
        assert_eq!(count11("111"), 1);
        assert_eq!(count11("11😃bc11"), 2);
        assert_eq!(count11("ab😃11x11x11"), 3);
        assert_eq!(count11("😃111"), 1);
    }
}
