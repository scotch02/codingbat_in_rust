// https://codingbat.com/prob/p173784
pub fn string_e(s: &str) -> bool {
    let mut result = 0;
    for ch in s.chars() {
        if ch == 'e' {
            result += 1;
        }
        if result > 3 {
            break;
        }
    }
    (1..=3).contains(&result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_e() {
        assert_eq!(string_e("Hello"), true);
        assert_eq!(string_e("Heelle"), true);
        assert_eq!(string_e("Heelele"), false);
    }
}
