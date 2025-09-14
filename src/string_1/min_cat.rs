// https://codingbat.com/prob/p105745
pub fn min_cat(a: &str, b: &str) -> String {
    let mut a_chars = a.chars();
    let mut b_chars = b.chars();

    let mut a_part_len = 0;
    let mut b_part_len = 0;

    while let (Some(a_ch), Some(b_ch)) = (a_chars.next_back(), b_chars.next_back()) {
        a_part_len += a_ch.len_utf8();
        b_part_len += b_ch.len_utf8();
    }

    let mut result = String::with_capacity(a_part_len + b_part_len);
    result.push_str(&a[(a.len() - a_part_len)..]);
    result.push_str(&b[(b.len() - b_part_len)..]);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_min_cat() {
        assert_eq!(min_cat("Hello", "Hi"), "loHi");
        assert_eq!(min_cat("Hello", "java"), "ellojava");
        assert_eq!(min_cat("java", "Hello"), "javaello");
        assert_eq!(min_cat("ja😊a", "He😊😊o"), "ja😊ae😊😊o"); // Assuming "ja😊a" has 3 chars and "He😊😊o" has 4 chars.
    }
}
