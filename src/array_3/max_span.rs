// https://codingbat.com/prob/p189576
use std::collections::HashMap;

pub fn max_span<T: AsRef<[i32]>>(arr: T) -> usize {
    let arr = arr.as_ref();
    let mut leftmost = HashMap::new();

    let mut result = 0;

    for (i, key) in arr.iter().enumerate() {
        let left = *leftmost.entry(key).or_insert(i);
        result = result.max(i - left + 1)
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_max_span() {
        assert_eq!(max_span(&[1, 2, 1, 1, 3]), 4);
        assert_eq!(max_span([1, 4, 2, 1, 4, 1, 4]), 6);
        assert_eq!(max_span(vec![1, 4, 2, 1, 4, 4, 4]), 6);
    }
}
