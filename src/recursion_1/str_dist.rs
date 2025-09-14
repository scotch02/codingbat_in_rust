// https://codingbat.com/prob/p195413
pub fn str_dist(s: &str, sub: &str) -> usize {
    if s.len() < sub.len() {
        return 0;
    }

    if s.starts_with(sub) && s.ends_with(sub) {
        // let mut len = 0;
        // for idx in 0..s.len() {
        //     if s.is_char_boundary(idx) {
        //         len += 1;
        //     }
        // }
        // return len;

        return (0..s.len()).filter(|idx| s.is_char_boundary(*idx)).count();
    }

    if !s.starts_with(sub) {
        let mut idx = 1;
        while !s.is_char_boundary(idx) {
            idx += 1
        }
        return str_dist(&s[idx..], sub);
    }

    if !s.ends_with(sub) {
        let mut idx = s.len() - 1;
        while !s.is_char_boundary(idx) {
            idx -= 1
        }
        return str_dist(&s[..idx], sub);
    }

    unreachable!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_str_dist() {
        assert_eq!(str_dist("catcowcat", "cat"), 9);
        assert_eq!(str_dist("catcowcat", "cow"), 3);
        assert_eq!(str_dist("cccatcowcatxx", "cat"), 9);
        assert_eq!(str_dist("😃abc😃abc😃", "😃abc"), 8);
    }
}
