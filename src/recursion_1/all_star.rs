// https://codingbat.com/prob/p183394
use std::iter::Peekable;
use std::str::Chars;

// fn all_star_tail(acc: &mut String, chars: &mut Peekable<Chars>) {
//     match (chars.next(), chars.peek()) {
//         (Some(ch), None) => {
//                 acc.push(ch);
//                 return
//             },
//         (Some(ch), Some(_)) => {
//                 acc.push(ch);
//                 acc.push('*');
//                 all_star_tail(acc, chars);
//             },
//         _ => unreachable!()
//     }
// }

pub fn all_star_tail(acc: &mut String, chars: &mut Peekable<Chars>) {
    if let Some(ch) = chars.next() {
        acc.push(ch);
        if chars.peek().is_some() {
            acc.push('*');
            all_star_tail(acc, chars);
        }
    }
}

pub fn all_star(s: &str) -> String {
    let mut result = String::new();
    let mut chars = s.chars().peekable();
    all_star_tail(&mut result, &mut chars);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_star() {
        assert_eq!(all_star("hello"), "h*e*l*l*o");
        assert_eq!(all_star("abc"), "a*b*c");
        assert_eq!(all_star("ab"), "a*b");
    }
}
