// https://codingbat.com/prob/p155405
pub fn square_up(n: usize) -> Vec<usize> {
    let mut result = vec![0; n * n];
    for group in 0..n {
        let mut value = 1;
        for offset in (0..n).rev() {
            if value <= group + 1 {
                result[group * n + offset] = value;
                value += 1;
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_square_up() {
        assert_eq!(square_up(3), vec![0, 0, 1, 0, 2, 1, 3, 2, 1]);
        assert_eq!(square_up(2), vec![0, 1, 2, 1]);
        assert_eq!(
            square_up(4),
            vec![0, 0, 0, 1, 0, 0, 2, 1, 0, 3, 2, 1, 4, 3, 2, 1]
        );
    }
}
