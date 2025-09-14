// https://codingbat.com/prob/p117334
pub fn string_splosion(s: &str) -> String {
    let mut result = String::new();
    let len = s.chars().count();
    for i in 1..=len {
        result.extend(s.chars().take(i));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_splosion() {
        assert_eq!(string_splosion("Code"), "CCoCodCode");
        assert_eq!(string_splosion("abc"), "aababc");
        assert_eq!(string_splosion("ab"), "aab");
    }
}
