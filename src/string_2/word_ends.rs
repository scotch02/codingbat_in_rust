// https://codingbat.com/prob/p147538
pub fn word_ends(s: &str, word: &str) -> String {
    let word_len = word.len();
    let s_len = s.len();
    let mut result = String::new();

    for (start, _) in s.match_indices(word) {
        // character before the word
        if start > 0 {
            // Go left from start to the UTF-8 character boundary
            let ch_before = s[..start].chars().next_back().unwrap();
            result.push(ch_before);
        }

        // character after the word
        if start + word_len < s_len {
            let ch_after = s[start + word_len..].chars().next().unwrap();
            result.push(ch_after);
        }
    }

    result
}

// fn word_ends(s: &str, word: &str) -> String {
//     let word_byte_len = word.len();
//
//     let words_byte_offsets: Vec<_> = s.match_indices(word)
//         .map(|(byte_idx, _)| {
//             byte_idx
//         })
//         .collect();
//
//     let mut prev: Option<usize> = None;
//
//     let mut chars_for_return: Vec<usize> = vec![];
//
//     for (byte_idx, _) in s.char_indices() {
//         if words_byte_offsets.contains(&byte_idx) {
//             if let Some(char_byte_idx) = prev {
//                 chars_for_return.push(char_byte_idx);
//             }
//
//             if byte_idx + word_byte_len < s.len() {
//                 chars_for_return.push(byte_idx + word_byte_len);
//             }
//         }
//
//         prev = Some(byte_idx);
//     }
//
//     chars_for_return.iter()
//         .map(|&byte_offset| {
//             let slice = &s[byte_offset..];
//             slice.chars().next().unwrap()
//         })
//         .collect()
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_word_ends() {
        assert_eq!(word_ends("abcXY123XYijk", "XY"), "c13i");
        assert_eq!(word_ends("XY123XY", "XY"), "13");
        assert_eq!(word_ends("XY1XY", "XY"), "11");
    }
}
