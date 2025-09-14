// https://codingbat.com/prob/p125185
pub fn mix_string(s1: &str, s2: &str) -> String {
    let mut chars1 = s1.chars();
    let mut chars2 = s2.chars();

    let mut result = String::with_capacity(s1.len() + s2.len());

    loop {
        match (chars1.next(), chars2.next()) {
            (None, None) => break,
            (Some(ch1), Some(ch2)) => {
                result.push(ch1);
                result.push(ch2);
            }
            (Some(ch), None) | (None, Some(ch)) => result.push(ch),
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mix_string() {
        assert_eq!(mix_string("abc", "xyz"), "axbycz");
        assert_eq!(mix_string("Hi", "There"), "HTihere");
        assert_eq!(mix_string("xxxx", "There"), "xTxhxexre");
    }
}
