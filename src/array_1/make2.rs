// https://codingbat.com/prob/p143461
pub fn make2(a: &[i32], b: &[i32]) -> [i32; 2] {
    #[allow(clippy::get_first)]
    let temp = [a.get(0), a.get(1), b.get(0), b.get(1)];

    // Safely unwrap Option and filter only Some elements
    let result: Vec<i32> = temp
        .iter()
        .filter_map(|&x| x) // filter_map automatically unwraps Some(x) and ignores None
        .take(2) // Take only the first two elements
        .cloned()
        .collect();

    result.try_into().unwrap() // Convert vector to array [i32; 2]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_make2() {
        assert_eq!(make2(&[4, 5], &[1, 2, 3]), [4, 5]);
        assert_eq!(make2(&[4], &[1, 2, 3]), [4, 1]);
        assert_eq!(make2(&[], &[1, 2]), [1, 2]);
    }
}
