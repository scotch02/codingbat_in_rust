// https://codingbat.com/prob/p194667
pub fn count_xx(s: &str) -> usize {
    let bytes = s.as_bytes();
    (0..s.len().saturating_sub(1))
        .filter(|&i| bytes[i] == b'x' && bytes[i + 1] == b'x')
        .count()
}

// fn count_xx(s: &str) -> usize {
//     let mut chars = s.chars();
//     let mut w = [None, None];
//     let mut count = 0;
//
//     while let Some(ch) = chars.next() {
//         w[0] = w[1];
//         w[1] = Some(ch);
//
//         match w {
//             [Some('x'), Some('x')] => count += 1,
//             _ => {}
//         }
//     }
//
//     count
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_xx() {
        assert_eq!(count_xx("abcxx"), 1);
        assert_eq!(count_xx("xxx"), 2);
        assert_eq!(count_xx("xxxx"), 3);
    }
}
