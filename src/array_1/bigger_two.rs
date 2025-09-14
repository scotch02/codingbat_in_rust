// https://codingbat.com/prob/p109537
pub fn bigger_two(a: [i32; 2], b: [i32; 2]) -> [i32; 2] {
    if a.iter().sum::<i32>() >= b.iter().sum::<i32>() {
        a
    } else {
        b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bigger_two() {
        assert_eq!(bigger_two([1, 2], [3, 4]), [3, 4]);
        assert_eq!(bigger_two([3, 4], [1, 2]), [3, 4]);
        assert_eq!(bigger_two([1, 1], [1, 2]), [1, 2]);
    }
}
