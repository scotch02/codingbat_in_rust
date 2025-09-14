// https://codingbat.com/prob/p103895
pub fn ends_ly(s: &str) -> bool {
    s.ends_with("ly")
}

// fn ends_ly(s: &str) -> bool {
//     let mut chars = s.chars();
//     match (chars.next_back(), chars.next_back()) {
//         (Some('y'), Some('l')) => true,
//         _ => false
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ends_ly() {
        assert_eq!(ends_ly("oddly"), true);
        assert_eq!(ends_ly("y"), false);
        assert_eq!(ends_ly("oddy"), false);
    }
}
