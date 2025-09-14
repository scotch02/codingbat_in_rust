// https://codingbat.com/prob/p170924
use std::iter::Peekable;
use std::str::Chars;

pub fn change_pi_tail(acc: &mut String, chars: &mut Peekable<Chars>) {
    match chars.next() {
        Some('p') if chars.peek() == Some(&'i') => {
            chars.next(); // Skip 'i'
            acc.push_str("3.14");
            change_pi_tail(acc, chars);
        }
        Some(c) => {
            acc.push(c);
            change_pi_tail(acc, chars);
        }
        None => (),
    }
}

pub fn change_pi(s: &str) -> String {
    let mut result = String::new();
    let mut chars = s.chars().peekable();
    change_pi_tail(&mut result, &mut chars);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_change_pi() {
        assert_eq!(change_pi("xpix"), "x3.14x");
        assert_eq!(change_pi("pipi"), "3.143.14");
        assert_eq!(change_pi("pip"), "3.14p");
        assert_eq!(change_pi("abcdf"), "abcdf");
        assert_eq!(change_pi("👍xpi👍x"), "👍x3.14👍x");
        assert_eq!(change_pi("👍pi👍pi"), "👍3.14👍3.14");
        assert_eq!(change_pi("👍pip"), "👍3.14p");
    }
}
