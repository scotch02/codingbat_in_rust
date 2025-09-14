// https://codingbat.com/prob/p138183
pub fn last_chars(a: &str, b: &str) -> String {
    let first = a.chars().next().unwrap_or('@');
    let second = b.chars().next_back().unwrap_or('@');

    let mut result = String::with_capacity(first.len_utf8() + second.len_utf8());
    result.push(first);
    result.push(second);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_last_chars() {
        assert_eq!(last_chars("last", "chars"), "ls");
        assert_eq!(last_chars("yo", "java"), "ya");
        assert_eq!(last_chars("hi", ""), "h@");
    }
}
