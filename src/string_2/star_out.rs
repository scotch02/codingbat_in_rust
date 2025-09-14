// https://codingbat.com/prob/p139564
pub fn star_out(s: &str) -> String {
    let byte_str_len = s.len();
    let mut remove = vec![false; byte_str_len]; // byte_str_len >= char_str_len

    let mut char_str_len = 0;

    for (idx, ch) in s.chars().enumerate() {
        char_str_len += 1;

        if ch == '*' {
            remove[idx] = true;

            if let Some(prev_idx) = idx.checked_sub(1)
                && let Some(prev) = remove.get_mut(prev_idx)
            {
                *prev = true;
            }

            if let Some(next) = remove.get_mut(idx + 1) {
                *next = true;
            }
        }
    }

    remove.truncate(char_str_len); // now remove.len() == char_str_len

    let mut result = String::with_capacity(s.len());

    for (idx, ch) in s.chars().enumerate() {
        if !remove[idx] {
            result.push(ch);
        }
    }

    result.shrink_to_fit();

    result
}

// use std::collections::HashSet;

// fn star_out(s: &str) -> String {
//     let chars = s.chars().collect::<Vec<char>>();
//     let mut for_remove = HashSet::new();
//
//     for idx in 0..chars.len() {
//         if chars[idx] == '*'- {
//             for_remove.insert(idx);
//
//             if idx >= 1 {
//                 for_remove.insert(idx - 1);
//             }
//
//             if (idx + 1) < chars.len() {
//                 for_remove.insert(idx + 1);
//             }
//         }
//     }
//
//     let mut result = String::new();
//
//     for idx in 0..chars.len() {
//         if !for_remove.contains(&idx) {
//             result.push(chars[idx]);
//         }
//     }
//
//     result
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_star_out() {
        assert_eq!(star_out("ab*cd"), "ad");
        assert_eq!(star_out("ab**cd"), "ad");
        assert_eq!(star_out("sm*eilly"), "silly");
        assert_eq!(star_out(""), "");
        assert_eq!(star_out("*"), "");
        assert_eq!(star_out("***"), "");
        assert_eq!(star_out("*abc"), "bc");
        assert_eq!(star_out("abc*"), "ab");
        assert_eq!(star_out("*abc*"), "b");
        assert_eq!(star_out("ab**cd"), "ad");
        assert_eq!(star_out("a*b*c*d"), "");
        assert_eq!(star_out("ab*cd*ef"), "af");
        assert_eq!(star_out("a*bc*de*f"), "");
        assert_eq!(star_out("💡a*b💡c*💡"), "💡💡");
        assert_eq!(star_out("abcdef"), "abcdef");
        assert_eq!(star_out("a*b*c"), "");
    }
}
