// https://codingbat.com/prob/p184496
pub fn no34<'a>(nums: &'a [&'a str]) -> Vec<&'a str> {
    nums.iter()
        .copied()
        // .filter(|s| {
        //     let char_len = s.chars().count();
        //     char_len != 3 && char_len != 4
        // })
        .filter(|s| !matches!(s.chars().count(), 3 | 4))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no34() {
        assert_eq!(no34(&["a", "bb", "ccc"]), vec!["a", "bb"]);
        assert_eq!(no34(&["a", "bb", "ccc", "dddd"]), vec!["a", "bb"]);
        assert_eq!(no34(&["ccc", "dddd", "apple"]), vec!["apple"]);
    }
}
