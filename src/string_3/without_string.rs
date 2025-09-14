// https://codingbat.com/prob/p192570
pub fn without_string(base: &str, remove: &str) -> String {
    if !base.is_ascii() || !remove.is_ascii() {
        panic!("This function does not support non-ASCII strings.")
    }

    let mut result = String::new();

    let mut prev = 0;

    for idx in base
        .to_lowercase()
        .match_indices(&remove.to_lowercase())
        .map(|(idx, _)| idx)
    {
        result.push_str(&base[prev..idx]);
        prev = idx + remove.len();
    }

    result.push_str(&base[prev..base.len()]);

    result
}

// This solution may not be optimal and does not support Unicode (since case conversion
// may cause string bloat/compression)

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_without_string() {
        assert_eq!(without_string("Hello there", "llo"), "He there");
        assert_eq!(without_string("Hello there", "e"), "Hllo thr");
        assert_eq!(without_string("Hello there", "x"), "Hello there");
    }
}
