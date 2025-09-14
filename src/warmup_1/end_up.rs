// https://codingbat.com/prob/p125268
pub fn end_up(s: &str) -> String {
    let count = s.chars().count();
    s.chars()
        .enumerate()
        .map(|(idx, ch)| {
            if count.saturating_sub(3) <= idx {
                ch.to_uppercase().next().unwrap_or(ch)
            } else {
                ch
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_end_up() {
        assert_eq!(end_up("Hello"), "HeLLO");
        assert_eq!(end_up("hi there"), "hi thERE");
        assert_eq!(end_up("hi"), "HI");
        assert_eq!(end_up("hello"), "heLLO");
        assert_eq!(end_up("a"), "A");
        assert_eq!(end_up("rustacean"), "rustacEAN");
        assert_eq!(end_up("🚀abc"), "🚀ABC");
    }
}
