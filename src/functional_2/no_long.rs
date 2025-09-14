// https://codingbat.com/prob/p194496
pub fn no_long<'a>(nums: &'a [&'a str]) -> Vec<&'a str> {
    nums.iter()
        .copied()
        .filter(|s| s.chars().count() < 4)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_long() {
        assert_eq!(no_long(&["this", "not", "too", "long"]), vec!["not", "too"]);
        assert_eq!(no_long(&["a", "bbb", "cccc"]), vec!["a", "bbb"]);
        assert_eq!(no_long(&["cccc", "cccc", "cccc"]), Vec::<&str>::new());
    }
}
