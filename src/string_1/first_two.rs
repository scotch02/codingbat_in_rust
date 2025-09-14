// https://codingbat.com/prob/p163411
pub fn first_two(s: &str) -> String {
    s.chars().take(2).collect()
}

// fn first_two(s: &str) -> String {
//     let mut result = String::new();
//
//     let mut chars = s.chars();
//
//     if let Some(ch) = chars.next() {
//         result.push(ch);
//     }
//
//     if let Some(ch) = chars.next() {
//         result.push(ch);
//     }
//
//     result
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_first_two() {
        assert_eq!(first_two("Hello"), "He");
        assert_eq!(first_two("abcdefg"), "ab");
        assert_eq!(first_two("ab"), "ab");
    }
}
