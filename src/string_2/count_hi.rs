// https://codingbat.com/prob/p147448
pub fn count_hi(s: &str) -> usize {
    let pattern = "hi";
    s.match_indices(pattern).count()
}

// fn count_hi(s: &str) -> usize {
//     let mut chars = s.chars();
//     let mut count = 0;
//     let mut prev = chars.next();
//
//     while let (Some(prev_ch), Some(ch)) = (prev, chars.next()) {
//         if prev_ch == 'h' && ch == 'i' {
//             count += 1;
//         }
//         prev = Some(ch);
//     }
//
//     count
// }
//
// fn count_hi(s: &str) -> usize {
//     let pattern = b"hi";
//
//     s.as_bytes()
//         .windows(pattern.len())
//         .filter(|w| w == pattern)
//         .count()
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_hi() {
        assert_eq!(count_hi("abc hi ho"), 1);
        assert_eq!(count_hi("ABChi hi"), 2);
        assert_eq!(count_hi("hihi"), 2);
    }
}
