// https://codingbat.com/prob/p130896
pub fn without_end(s: &str) -> String {
    // let len = s.chars().count();
    // s.chars().skip(1).take(len - 2).collect()

    let mut chars = s.chars();
    chars.next();
    chars.next_back();
    chars.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_without_end() {
        assert_eq!(without_end("Hello"), "ell");
        assert_eq!(without_end("java"), "av");
        assert_eq!(without_end("coding"), "odin");
    }
}
