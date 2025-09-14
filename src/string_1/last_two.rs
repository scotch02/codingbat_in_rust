// https://codingbat.com/prob/p194786
pub fn last_two(s: &str) -> String {
    let mut chars = s.chars();

    let before_last = chars.next_back();
    let last = chars.next_back();

    let mut result = String::with_capacity(s.len());

    for ch in chars {
        result.push(ch);
    }

    if let Some(ch) = before_last {
        result.push(ch);
    }

    if let Some(ch) = last {
        result.push(ch);
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_last_two() {
        assert_eq!(last_two("coding"), "codign");
        assert_eq!(last_two("cat"), "cta");
        assert_eq!(last_two("ab"), "ba");
        assert_eq!(last_two(""), "");
        assert_eq!(last_two("a"), "a");
        assert_eq!(last_two("😊"), "😊");
        assert_eq!(last_two("😊a"), "a😊");
        assert_eq!(last_two("😊a😊"), "😊😊a");
    }
}
