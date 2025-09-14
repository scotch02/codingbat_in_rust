// https://codingbat.com/prob/p175762
pub fn bob_there(s: &str) -> bool {
    let mut chars = s.chars();
    let mut w = [chars.next(), chars.next(), chars.next()];

    loop {
        if let [Some('b'), Some(_), Some('b')] = w {
            return true;
        }

        if let Some(ch) = chars.next() {
            w[0] = w[1];
            w[1] = w[2];
            w[2] = Some(ch);
        } else {
            break;
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bob_there() {
        assert_eq!(bob_there("abcbob"), true);
        assert_eq!(bob_there("b9b"), true);
        assert_eq!(bob_there("bac"), false);
    }
}
