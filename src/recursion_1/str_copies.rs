// https://codingbat.com/prob/p118182
pub fn str_copies(s: &str, sub: &str, n: usize) -> bool {
    if n == 0 {
        return true;
    }

    if s.len() < sub.len() {
        return false;
    }

    let mut idx = 1;
    while !s.is_char_boundary(idx) {
        idx += 1
    }

    str_copies(&s[idx..], sub, if s.starts_with(sub) { n - 1 } else { n })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_str_copies() {
        assert_eq!(str_copies("catcowcat", "cat", 2), true);
        assert_eq!(str_copies("catcowcat", "cow", 2), false);
        assert_eq!(str_copies("catcowcat", "cow", 1), true);
        assert_eq!(str_copies("😃abc😃abc😃", "😃abc", 2), true);
    }
}
