// https://codingbat.com/prob/p170371
use std::str::Chars;

pub fn count_x_tail(acc: u32, mut chars: Chars) -> u32 {
    match chars.next() {
        Some('x') => count_x_tail(acc + 1, chars),
        Some(_) => count_x_tail(acc, chars),
        _ => acc,
    }
}

pub fn count_x(s: &str) -> u32 {
    let chars = s.chars();
    count_x_tail(0, chars)
}

// fn count_x_tail(acc: u32, s: &str) -> u32 {
//     if s.is_empty() {
//         acc
//     } else if &s[0..1] == "x" {
//         count_x_tail(acc + 1, &s[1..])
//     } else {
//         count_x_tail(acc, &s[1..])
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_x() {
        assert_eq!(count_x("xxhixx"), 4);
        assert_eq!(count_x("xhixhix"), 3);
        assert_eq!(count_x("hi"), 0);
        assert_eq!(count_x("👍x👍xhixx"), 4);
        assert_eq!(count_x("👍xhixhix👍"), 3);
        assert_eq!(count_x("hi"), 0);
    }
}
