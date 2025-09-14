// https://codingbat.com/prob/p136351
pub fn front3(s: &str) -> String {
    let result: String = s.chars().take(3).collect();
    result.repeat(3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_front3() {
        assert_eq!(front3("Java"), "JavJavJav");
        assert_eq!(front3("Chocolate"), "ChoChoCho");
        assert_eq!(front3("abc"), "abcabcabc");
        assert_eq!(front3("😉"), "😉😉😉");
    }
}
