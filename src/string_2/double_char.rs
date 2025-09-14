// https://codingbat.com/prob/p165312
pub fn double_char(s: &str) -> String {
    s.chars().flat_map(|c| [c, c]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_double_char() {
        assert_eq!(double_char("The"), "TThhee");
        assert_eq!(double_char("AAbb"), "AAAAbbbb");
        assert_eq!(double_char("Hi-There"), "HHii--TThheerree");
    }
}
