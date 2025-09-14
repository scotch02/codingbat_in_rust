// https://codingbat.com/prob/p151940
pub fn without_x(s: &str) -> &str {
    let s = s.strip_prefix('x').unwrap_or(s);
    s.strip_suffix('x').unwrap_or(s)
}

// fn without_x(s: &str) -> &str {
//     let mut result = s;
//
//     if result.get(0..1) == Some("x") {
//         result = &result[1..];
//     }
//
//     if result.get((result.len() - 1)..result.len()) == Some("x") {
//         result = &result[..result.len() - 1];
//     }
//
//     result
// }
//
// fn without_x(s: &str) -> &str {
//     let mut start = 0;
//     let mut end = s.len();
//
//     if s.starts_with('x') {
//         start = 'x'.len_utf8(); // advance by 1 byte since 'x' is ASCII
//     }
//
//     if s.ends_with('x') && end > start {
//         end -= 'x'.len_utf8(); // move back by 1 byte, if string isn't empty after prefix cut
//     }
//
//     &s[start..end]
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_without_x() {
        assert_eq!(without_x("xHix"), "Hi");
        assert_eq!(without_x("xHi"), "Hi");
        assert_eq!(without_x("Hxix"), "Hxi");
    }
}
