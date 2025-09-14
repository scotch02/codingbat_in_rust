// https://codingbat.com/prob/p130781
pub fn right2(s: &str) -> String {
    let mut chars = s.chars();

    let new_second = chars
        .next_back()
        .unwrap_or_else(|| panic!("Input must have at least 2 characters"));
    let new_first = chars
        .next_back()
        .unwrap_or_else(|| panic!("Input must have at least 2 characters"));

    let mut result = String::with_capacity(s.len());
    result.push(new_first);
    result.push(new_second);

    let prefix_len = s.len() - new_first.len_utf8() - new_second.len_utf8();
    result.push_str(&s[..prefix_len]);

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_right2() {
        assert_eq!(right2("Hello"), "loHel");
        assert_eq!(right2("java"), "vaja");
        assert_eq!(right2("Hi"), "Hi");
        assert_eq!(right2("абвгд"), "гдабв");
    }
}
