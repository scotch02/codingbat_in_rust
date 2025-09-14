// https://codingbat.com/prob/p139076
pub fn at_first(s: &str) -> String {
    let mut chars = s.chars();
    let ch1 = chars.next().unwrap_or('@');
    let ch2 = chars.next().unwrap_or('@');

    let mut result = String::with_capacity(ch1.len_utf8() + ch2.len_utf8());
    result.push(ch1);
    result.push(ch2);
    result
}

// fn at_first(s: &str) -> String {
//     let mut chars = s.chars();
//     match (chars.next(), chars.next()) {
//         (Some(ch1), Some(ch2)) => {
//             let mut result = String::with_capacity(ch1.len_utf8() + ch2.len_utf8());
//             result.push(ch1);
//             result.push(ch2);
//             result
//         },
//         (Some(ch1), None) => {
//             let mut result = String::with_capacity(ch1.len_utf8() + '@'.len_utf8());
//             result.push(ch1);
//             result.push('@');
//             result
//         },
//         (None, None) => {
//             "@@".to_string()
//         },
//         _ => unreachable!()
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_at_first() {
        assert_eq!(at_first("hello"), "he");
        assert_eq!(at_first("hi"), "hi");
        assert_eq!(at_first("h"), "h@");
    }
}
