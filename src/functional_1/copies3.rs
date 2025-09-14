// https://codingbat.com/prob/p181634
#[allow(dead_code)]
fn copies3(strings: &[&str]) -> Vec<String> {
    //strings.iter().map(|s| format!("{}{}{}", s, s, s)).collect()
    // strings.iter().map(|s| String::from(*s) + *s + *s).collect()
    strings.iter().map(|s| s.repeat(3)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_copies3_examples() {
        assert_eq!(
            copies3(&["a", "bb", "ccc"]),
            vec!["aaa", "bbbbbb", "ccccccccc"]
        );
        assert_eq!(copies3(&["24", "a", ""]), vec!["242424", "aaa", ""]);
        assert_eq!(
            copies3(&["hello", "there"]),
            vec!["hellohellohello", "theretherethere"]
        );
    }

    #[test]
    fn test_copies3_edge_cases() {
        assert_eq!(copies3(&[]), Vec::<String>::new());
        assert_eq!(copies3(&[""]), vec![""]);
        assert_eq!(copies3(&["x"]), vec!["xxx"]);
    }
}
