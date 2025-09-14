// https://codingbat.com/prob/p191914
pub fn not_string(s: &str) -> String {
    if !s.starts_with("not") {
        let mut result = String::from("not ");
        result.push_str(s);
        result
    } else {
        String::from(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_not_string() {
        assert_eq!(not_string("candy"), "not candy");
        assert_eq!(not_string("x"), "not x");
        assert_eq!(not_string("not bad"), "not bad");
    }
}
