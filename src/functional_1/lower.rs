// https://codingbat.com/prob/p186894
pub fn lower(strings: &[&str]) -> Vec<String> {
    strings.iter().map(|s| s.to_lowercase()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lower() {
        assert_eq!(lower(&["Hello", "Hi"]), vec!["hello", "hi"]);
        assert_eq!(lower(&["AAA", "BBB", "ccc"]), vec!["aaa", "bbb", "ccc"]);
        assert_eq!(lower(&["KitteN", "ChocolaTE"]), vec!["kitten", "chocolate"]);
    }
}
