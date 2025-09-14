// https://codingbat.com/prob/p141494
pub fn start_word<'a>(s: &'a str, word: &str) -> &'a str {
    let mut char_pairs = s.chars().zip(word.chars());
    let mut result_len = 0;

    let Some((s_ch, _)) = char_pairs.next() else {
        return "";
    };
    result_len += s_ch.len_utf8();

    for (s_ch, w_ch) in char_pairs {
        if s_ch != w_ch {
            return "";
        }
        result_len += s_ch.len_utf8();
    }

    &s[..result_len]
}

// fn start_word<'a>(s: &'a str, word: &str) -> &'a str {
//     let mut chars = s.chars();
//     let mut result_len = 0;
//
//     let first_char = chars.next();
//     if first_char.is_some() {
//       result_len += first_char.unwrap().len_utf8();
//     } else {
//         return &""
//     }
//
//     let mut pattern = word.chars();
//     pattern.next();
//
//     for p_ch in pattern {
//         let ch_opt = chars.next();
//         if ch_opt.is_none() || p_ch != ch_opt.unwrap() {
//             return &""
//         }
//         result_len += p_ch.len_utf8();
//     }
//
//     &s[..result_len]
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_start_word() {
        assert_eq!(start_word("hippo", "hi"), "hi");
        assert_eq!(start_word("hippo", "xip"), "hip");
        assert_eq!(start_word("hippo", "i"), "h");
    }
}
