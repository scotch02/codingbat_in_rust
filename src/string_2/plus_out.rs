// https://codingbat.com/prob/p170829
pub fn plus_out(s: &str, word: &str) -> String {
    let word_byte_len = word.len();

    let mut saved_flags = vec![false; s.len()];

    s.match_indices(word)
        .map(|(byte_offset, _)| byte_offset)
        .flat_map(|byte_offset| byte_offset..(byte_offset + word_byte_len))
        .for_each(|byte_offset| {
            saved_flags[byte_offset] = true;
        });

    s.char_indices()
        .map(
            |(ch_byte_offset, ch)| {
                if saved_flags[ch_byte_offset] { ch } else { '+' }
            },
        )
        .collect()
}

// use std::collections::HashSet;

// fn plus_out(s: &str, word: &str) -> String {
//     let word_byte_len = word.len();
//
//     let bytes_well_be_saved = s.match_indices(word)
//         .map(|(byte_offset, _)| byte_offset)
//         .flat_map(|byte_offset| {
//             byte_offset..(byte_offset + word_byte_len)
//         })
//         .collect::<HashSet<_>>();
//
//     s.char_indices()
//         .map(|(ch_byte_offset, ch)| {
//             if bytes_well_be_saved.contains(&ch_byte_offset) {
//                 ch
//             } else {
//                 '+'
//             }
//         })
//         .collect()
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plus_out() {
        assert_eq!(plus_out("12xy34", "xy"), "++xy++");
        assert_eq!(plus_out("12xy34", "1"), "1+++++");
        assert_eq!(plus_out("12xy34xyabcxy", "xy"), "++xy++xy+++xy");
    }
}

// use std::time::Instant;
// use std::collections::HashSet;

// fn plus_out_hashset(s: &str, word: &str) -> String {
//     let word_byte_len = word.len();

//     let bytes_will_be_saved = s.match_indices(word)
//         .map(|(byte_offset, _)| byte_offset)
//         .flat_map(|byte_offset| {
//             byte_offset..(byte_offset + word_byte_len)
//         })
//         .collect::<HashSet<_>>();

//     s.char_indices()
//         .map(|(ch_byte_offset, ch)| {
//             if bytes_will_be_saved.contains(&ch_byte_offset) {
//                 ch
//             } else {
//                 '+'
//             }
//         })
//         .collect()
// }

// fn plus_out_vecbool(s: &str, word: &str) -> String {
//     let word_byte_len = word.len();

//     let mut saved_flags = vec![false; s.len()];

//     s.match_indices(word)
//         .map(|(byte_offset, _)| byte_offset)
//         .flat_map(|byte_offset| {
//             byte_offset..(byte_offset + word_byte_len)
//         })
//         .for_each(|byte_offset| {
//             saved_flags[byte_offset] = true;
//         });

//     s.char_indices()
//         .map(|(ch_byte_offset, ch)| {
//             if saved_flags[ch_byte_offset] {
//                 ch
//             } else {
//                 '+'
//             }
//         })
//         .collect()
// }

// fn main() {
//     let text = "12xy34xyabcxy12xy34xyabcxy12xy34xyabcxy12xy34xyabcxy12xy34xyabcxy";
//     let word = "xy";

//     // Run each variant 100_000 times to make the time noticeable
//     let iterations = 100_000;

//     // HashSet
//     let start = Instant::now();
//     for _ in 0..iterations {
//         let _ = plus_out_hashset(text, word);
//     }
//     let duration_hashset = start.elapsed();

//     // Vec<bool>
//     let start = Instant::now();
//     for _ in 0..iterations {
//         let _ = plus_out_vecbool(text, word);
//     }
//     let duration_vecbool = start.elapsed();

//     println!("HashSet version took: {:?}", duration_hashset);
//     println!("Vec<bool> version took: {:?}", duration_vecbool);
// }
