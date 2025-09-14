// https://codingbat.com/prob/p129952
pub fn get_sandwich(s: &str) -> &str {
    let bread = "bread";

    if let (Some(first_idx), Some(last_idx)) = (s.find(bread), s.rfind(bread)) {
        let result_first_idx = first_idx + bread.len();
        if result_first_idx < last_idx {
            return &s[result_first_idx..last_idx];
        }
    }

    ""
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_sandwich() {
        assert_eq!(get_sandwich("breadjambread"), "jam");
        assert_eq!(get_sandwich("xxbreadjambreadyy"), "jam");
        assert_eq!(get_sandwich("xxbreadyy"), "");
    }
}
