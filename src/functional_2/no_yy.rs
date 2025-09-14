// https://codingbat.com/prob/p115967
pub fn no_yy<'a>(nums: &'a [&'a str]) -> Vec<String> {
    nums.iter()
        .copied()
        .map(|s| {
            let mut r = String::with_capacity(s.len() + 'y'.len_utf8());
            r.push_str(s);
            r.push('y');
            r
        })
        .filter(|s| !s.ends_with("yy"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_yy() {
        assert_eq!(no_yy(&["a", "b", "c"]), vec!["ay", "by", "cy"]);
        assert_eq!(no_yy(&["a", "b", "cy"]), vec!["ay", "by"]);
        assert_eq!(no_yy(&["xx", "ya", "zz"]), vec!["xxy", "yay", "zzy"]);
    }
}
