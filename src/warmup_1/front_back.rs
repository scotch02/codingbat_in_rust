// https://codingbat.com/prob/p123384
pub fn front_back(s: &str) -> String {
    let mut chars: Vec<_> = s.chars().collect(); // The compiler will understand that this is Vec<char>
    let len = chars.len();
    if len > 1 {
        chars.swap(0, len - 1);
    }
    chars.into_iter().collect() // Collect back into String
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_front_back() {
        assert_eq!(front_back("code"), "eodc");
        assert_eq!(front_back("a"), "a");
        assert_eq!(front_back("ab"), "ba");
        assert_eq!(front_back("👋hello"), "ohell👋");
        assert_eq!(front_back("h👋"), "👋h");
    }
}
