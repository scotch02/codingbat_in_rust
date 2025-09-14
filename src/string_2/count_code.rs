// https://codingbat.com/prob/p123614
pub fn count_code(s: &str) -> usize {
    let mut chars = s.chars();
    let mut w = [chars.next(), chars.next(), chars.next(), chars.next()];
    let mut count = 0;

    loop {
        if let [Some('c'), Some('o'), Some(_), Some('e')] = w {
            count += 1;
        }

        if let Some(ch) = chars.next() {
            w[0] = w[1];
            w[1] = w[2];
            w[2] = w[3];
            w[3] = Some(ch);
        } else {
            break;
        }
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_code() {
        assert_eq!(count_code("aaacodebbb"), 1);
        assert_eq!(count_code("codexxcode"), 2);
        assert_eq!(count_code("cozexxcope"), 2);
    }
}
