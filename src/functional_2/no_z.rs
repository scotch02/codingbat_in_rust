// https://codingbat.com/prob/p105671
pub fn no_z<'a>(nums: &'a [&'a str]) -> Vec<&'a str> {
    nums.iter().copied().filter(|s| !s.contains('z')).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_z() {
        assert_eq!(no_z(&["aaa", "bbb", "aza"]), vec!["aaa", "bbb"]);
        assert_eq!(no_z(&["hziz", "hzello", "hi"]), vec!["hi"]);
        assert_eq!(
            no_z(&["hello", "howz", "are", "youz"]),
            vec!["hello", "are"]
        );
    }
}
