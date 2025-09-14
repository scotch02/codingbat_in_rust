// https://codingbat.com/prob/p152339
pub fn repeat_end(s: &str, n: usize) -> String {
    assert!(n <= s.len());
    if n == 0 {
        return String::new();
    }

    let mut char_indices = s.char_indices();
    let idx_ch = char_indices.nth_back(n - 1);

    if let Some((idx, _)) = idx_ch {
        let mut result = String::with_capacity((s.len() - idx) * n);
        for _ in 0..n {
            result.push_str(&s[idx..]);
        }
        result
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_repeat_end() {
        assert_eq!(repeat_end("Hello", 3), "llollollo");
        assert_eq!(repeat_end("Hello", 2), "lolo");
        assert_eq!(repeat_end("Hello", 1), "o");
    }
}
