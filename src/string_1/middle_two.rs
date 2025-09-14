// https://codingbat.com/prob/p137729
pub fn middle_two(s: &str) -> String {
    // Built-in function (closure) to find the two middle characters
    let find_middle_two = |s: &str| -> (char, char) {
        let mut chars = s.chars();
        let mut left_mid = None;
        let mut right_mid = None;

        while let (Some(left), Some(right)) = (chars.next(), chars.next_back()) {
            left_mid = Some(left);
            right_mid = Some(right);
        }

        (
            left_mid.expect("Expected at least two characters"),
            right_mid.expect("Expected at least two characters"),
        )
    };

    let (c1, c2) = find_middle_two(s);

    let mut result = String::with_capacity(c1.len_utf8() + c2.len_utf8());
    result.push(c1);
    result.push(c2);

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_middle_two() {
        assert_eq!(middle_two("string"), "ri");
        assert_eq!(middle_two("code"), "od");
        assert_eq!(middle_two("Practice"), "ct");
    }
}
