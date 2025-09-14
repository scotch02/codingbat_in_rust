// https://codingbat.com/prob/p170181
pub fn add_star(strings: &[&str]) -> Vec<String> {
    // strings.iter().map(|s| {
    //     let mut s_new = String::from(*s);
    //     s_new.push('*');
    //     s_new
    // }).collect()

    strings.iter().map(|s| format!("{}*", s)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_star() {
        assert_eq!(add_star(&["a", "bb", "ccc"]), vec!["a*", "bb*", "ccc*"]);
        assert_eq!(add_star(&["hello", "there"]), vec!["hello*", "there*"]);
        assert_eq!(add_star(&["*"]), vec!["**"]);
    }
}
