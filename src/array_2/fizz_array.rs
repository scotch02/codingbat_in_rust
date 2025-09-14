// https://codingbat.com/prob/p180920
pub fn fizz_array(n: usize) -> Vec<usize> {
    (0..n).collect::<Vec<usize>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fizz_array() {
        assert_eq!(fizz_array(4), vec![0, 1, 2, 3]);
        assert_eq!(fizz_array(1), vec![0]);
        assert_eq!(fizz_array(10), vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
    }
}
