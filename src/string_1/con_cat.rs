// https://codingbat.com/prob/p132118
pub fn con_cat(a: &str, b: &str) -> String {
    if a.is_empty() {
        return b.to_string();
    }

    if b.is_empty() {
        return a.to_string();
    }

    let the_last_in_a = a.chars().last();

    let mut b_chars = b.chars();
    let the_first_in_b = b_chars.next();

    if the_last_in_a == the_first_in_b {
        let mut result =
            String::with_capacity(a.len() + b.len() - the_first_in_b.unwrap().len_utf8());
        result.push_str(a);
        b_chars.for_each(|ch| result.push(ch));
        result
    } else {
        let mut result = String::with_capacity(a.len() + b.len());
        result.push_str(a);
        result.push_str(b);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_con_cat() {
        assert_eq!(con_cat("abc", "cat"), "abcat");
        assert_eq!(con_cat("dog", "cat"), "dogcat");
        assert_eq!(con_cat("abc", ""), "abc");
    }
}
