// https://codingbat.com/prob/p172267
pub fn first_half(s: &str) -> String {
    let len = s.chars().count();
    s.chars().take(len / 2).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_first_half() {
        assert_eq!(first_half("WooHoo"), "Woo");
        assert_eq!(first_half("HelloThere"), "Hello");
        assert_eq!(first_half("abcdef"), "abc");
    }
}
