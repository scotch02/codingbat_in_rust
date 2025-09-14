// https://codingbat.com/prob/p126212
pub fn string_yak<T: AsRef<str>>(s: T) -> String {
    let s = s.as_ref();
    let mut chars = s.chars();

    let mut w = [chars.next(), chars.next(), chars.next()];
    let mut result = String::with_capacity(s.len());

    while let [Some(ch0), Some(_), Some(ch2)] = w {
        if ch0 == 'y' && ch2 == 'k' {
            w = [chars.next(), chars.next(), chars.next()];
            continue;
        }

        result.push(ch0);
        w = [w[1], w[2], chars.next()];
    }

    if let Some(ch) = w[0] {
        result.push(ch);
    }

    if let Some(ch) = w[1] {
        result.push(ch);
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_yak() {
        assert_eq!(string_yak("yakpak"), "pak");
        assert_eq!(string_yak("pakyak"), "pak");
        assert_eq!(string_yak("yak123ya"), "123ya");
    }
}
