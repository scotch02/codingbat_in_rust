// https://codingbat.com/prob/p168564
pub fn combo_string(a: &str, b: &str) -> String {
    if a.chars().count() < b.chars().count() {
        format!("{a}{b}{a}")
    } else {
        format!("{b}{a}{b}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_combo_string() {
        assert_eq!(combo_string("Hello", "hi"), "hiHellohi");
        assert_eq!(combo_string("hi", "Hello"), "hiHellohi");
        assert_eq!(combo_string("aaa", "b"), "baaab");
    }
}
