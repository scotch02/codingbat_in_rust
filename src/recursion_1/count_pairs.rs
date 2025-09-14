// https://codingbat.com/prob/p154048
pub fn count_pairs_tail(acc: usize, chars: &[char], idx: usize) -> usize {
    if idx + 2 >= chars.len() {
        return acc;
    }

    count_pairs_tail(
        acc + (chars[idx] != chars[idx + 1] && chars[idx] == chars[idx + 2]) as usize,
        chars,
        idx + 1,
    )
}

pub fn count_pairs(s: &str) -> usize {
    // let chars: Vec<char> = s.chars().collect();
    // count_pairs_tail(0, &chars, 0)

    count_pairs_tail(0, &(s.chars().collect::<Vec<_>>()), 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_pairs() {
        assert_eq!(count_pairs("axa"), 1);
        assert_eq!(count_pairs("axax"), 2);
        assert_eq!(count_pairs("axbx"), 1);
        assert_eq!(count_pairs("😃x😃"), 1);
        assert_eq!(count_pairs("😃x😃x"), 2);
        assert_eq!(count_pairs("ax😃x"), 1);
    }
}
