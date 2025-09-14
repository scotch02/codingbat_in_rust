// https://codingbat.com/prob/p195714
pub fn count_triple(s: &str) -> usize {
    let mut chars = s.chars();
    let mut w = [chars.next(), chars.next(), chars.next()];

    let mut result = 0;

    while let [Some(ch1), Some(ch2), Some(ch3)] = w {
        if ch1 == ch2 && ch2 == ch3 {
            result += 1;
        }

        w = [w[1], w[2], chars.next()];
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_triple() {
        assert_eq!(count_triple("abcXXXabc"), 1);
        assert_eq!(count_triple("xxxabyyyycd"), 3);
        assert_eq!(count_triple("a"), 0);
    }
}
