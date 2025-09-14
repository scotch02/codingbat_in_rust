// https://codingbat.com/prob/p151359
pub fn without_x2(s: &str) -> String {
    let mut chars = s.chars();

    let mut result = String::with_capacity(s.len());

    if let Some(ch) = chars.next()
        && ch != 'x'
    {
        result.push(ch);
    }

    if let Some(ch) = chars.next()
        && ch != 'x'
    {
        result.push(ch);
    }

    result.extend(chars);
    // result.shrink_to_fit();
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_without_x2() {
        assert_eq!(without_x2("xHi"), "Hi");
        assert_eq!(without_x2("Hxi"), "Hi");
        assert_eq!(without_x2("Hi"), "Hi");
    }
}
