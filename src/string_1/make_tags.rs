// https://codingbat.com/prob/p147483
pub fn make_tags(tag: &str, word: &str) -> String {
    format!("<{tag}>{word}</{tag}>")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_make_tags() {
        assert_eq!(make_tags("i", "Yay"), "<i>Yay</i>");
        assert_eq!(make_tags("i", "Hello"), "<i>Hello</i>");
        assert_eq!(make_tags("cite", "Yay"), "<cite>Yay</cite>");
    }
}
