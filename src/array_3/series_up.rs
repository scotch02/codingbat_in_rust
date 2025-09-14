// https://codingbat.com/prob/p104090
pub fn series_up(n: usize) -> Vec<usize> {
    let mut result = Vec::with_capacity(n * (n + 1) / 2);

    for i in 1..=n {
        for j in 1..i + 1 {
            result.push(j);
        }
    }

    result
}

// gpt
// fn series_up(n: usize) -> Vec<usize> {
//     (1..=n).flat_map(|i| 1..=i).collect()
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_series_up() {
        assert_eq!(series_up(3), vec![1, 1, 2, 1, 2, 3]);
        assert_eq!(series_up(4), vec![1, 1, 2, 1, 2, 3, 1, 2, 3, 4]);
        assert_eq!(series_up(2), vec![1, 1, 2]);
    }
}
