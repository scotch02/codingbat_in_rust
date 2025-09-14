// https://codingbat.com/prob/p139411
pub fn mirror_ends(s: &str) -> &str {
    let mut chars = s.chars();
    let mut rev = s.chars().rev();

    let mut byte_len = 0;

    while let (Some(ch1), Some(ch2)) = (chars.next(), rev.next()) {
        if ch1 == ch2 {
            byte_len += ch1.len_utf8();
        } else {
            break;
        }
    }

    &s[..byte_len]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mirror_ends() {
        assert_eq!(mirror_ends("abXYZba"), "ab");
        assert_eq!(mirror_ends("abca"), "a");
        assert_eq!(mirror_ends("aba"), "aba");
    }
}
