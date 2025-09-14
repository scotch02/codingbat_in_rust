// https://codingbat.com/prob/p186759
pub fn double_x(s: &str) -> bool {
    let mut chars = s.chars();
    while let Some(ch) = chars.next() {
        if ch == 'x' {
            if let Some('x') = chars.next() {
                return true;
            } else {
                return false;
            }
        }
    }
    false
}

// fn double_x(s: &str) -> bool {
//     let ch = 'x';
//     if let Some(ch_byte_idx) = s.find(ch) {
//         let next_ch_byte_idx = ch_byte_idx + ch.len_utf8();
//         return next_ch_byte_idx < s.len()
//             && s[next_ch_byte_idx..next_ch_byte_idx + ch.len_utf8()] == ch.to_string()
//     }
//
//     false
// }
//
// fn double_x(s: &str) -> bool {
//     let bytes = s.as_bytes();
//     for i in 0..bytes.len().saturating_sub(1) {
//         if bytes[i] == b'x' && bytes[i + 1] == b'x' {
//             return true;
//         }
//     }
//     false
// }
//
// fn double_x(s: &str) -> bool {
//     s.find('x') == s.find("xx")    // not entirely correct if 'x' is not in the string at all
// }
//
// fn double_x(s: &str) -> bool {
//     if let (Some(first), Some(second)) = (s.find('x'), s.find("xx")) {
//         first == second
//     } else {
//         false
//     }
// }
//
// fn double_x(s: &str) -> bool {
//     match (s.find('x'), s.find("xx')) {
//         (Some(first), Some(double)) => first == double,
//         _ => false,
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_double_x() {
        assert_eq!(double_x("axxbb"), true);
        assert_eq!(double_x("axaxax"), false);
        assert_eq!(double_x("xxxxx"), true);
        assert_eq!(double_x("x💣x"), false);
    }
}
