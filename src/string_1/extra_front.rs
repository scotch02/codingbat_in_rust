// https://codingbat.com/prob/p172063
pub fn extra_front(s: &str) -> String {
    s.chars().take(2).collect::<String>().repeat(3)
}

// fn extra_front(s: &str) -> String {
//     let prefix = s.chars().take(2).collect::<String>();
//
//     let mut result = String::with_capacity(prefix.len() * 3);
//
//     result.push_str(&prefix);
//     result.push_str(&prefix);
//     result.push_str(&prefix);
//
//     result
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extra_front() {
        assert_eq!(extra_front("Hello"), "HeHeHe");
        assert_eq!(extra_front("ab"), "ababab");
        assert_eq!(extra_front("H"), "HHH");
        assert_eq!(extra_front("😊"), "😊😊😊");
        assert_eq!(extra_front(""), "");
        assert_eq!(extra_front("😊ello"), "😊e😊e😊e");
    }
}
