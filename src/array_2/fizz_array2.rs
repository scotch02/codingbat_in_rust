// https://codingbat.com/prob/p178353
pub fn fizz_array2(n: usize) -> Vec<String> {
    (0..n).map(|n| n.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fizz_array2() {
        assert_eq!(fizz_array2(4), vec!["0", "1", "2", "3"]);
        assert_eq!(
            fizz_array2(10),
            vec!["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]
        );
        assert_eq!(fizz_array2(2), vec!["0", "1"]);
        assert_eq!(fizz_array2(0), Vec::<String>::new());
    }
}
