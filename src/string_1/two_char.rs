// https://codingbat.com/prob/p144623
pub fn two_char(s: &str, idx: usize) -> String {
    let sub = s.chars().skip(idx).take(2).collect::<String>();
    if sub.chars().count() == 2 {
        sub
    } else {
        s.chars().take(2).collect()
    }
}

// fn two_char(s: &str, idx: usize) -> String {
//     let chars = s.chars();
//     let fallback = chars.clone().take(2);
//
//     let mut result_data = chars.skip(idx).take(2).collect::<Vec<char>>();
//     if result_data.len() < 2 {
//         result_data = fallback.collect::<Vec<char>>();
//     }
//
//     let mut result = String::with_capacity(result_data[0].len_utf8() + result_data[1].len_utf8());
//     result.extend(result_data.into_iter());
//     result
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_two_char() {
        assert_eq!(two_char("java", 0), "ja");
        assert_eq!(two_char("java", 2), "va");
        assert_eq!(two_char("java", 3), "ja");
    }
}
