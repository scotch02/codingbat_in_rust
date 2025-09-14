// https://codingbat.com/prob/p171260
pub fn string_x<T: AsRef<str>>(s: T) -> String {
    let s = s.as_ref();
    let mut chars = s.chars();

    let maybe_first = chars.next();
    let maybe_last = chars.next_back();
    let middle = chars.filter(|ch| *ch != 'x');

    let mut result = String::with_capacity(s.len());

    if let Some(ch) = maybe_first {
        result.push(ch);
    }

    result.extend(middle);

    if let Some(ch) = maybe_last {
        result.push(ch);
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_x() {
        assert_eq!(string_x("xxHxix"), "xHix");
        assert_eq!(string_x("abxxxcd"), "abcd");
        assert_eq!(string_x("xabxxxcdx"), "xabcdx");
    }
}
