// https://codingbat.com/prob/p105967
pub fn no_x(strings: &[&str]) -> Vec<String> {
    strings.iter().map(|s| s.replace("x", "")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_x() {
        assert_eq!(no_x(&["ax", "bb", "cx"]), vec!["a", "bb", "c"]);
        assert_eq!(no_x(&["xxax", "xbxbx", "xxcx"]), vec!["a", "bb", "c"]);
        assert_eq!(no_x(&["x"]), vec![""]);
    }
}
