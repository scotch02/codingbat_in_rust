// https://codingbat.com/prob/p146449
pub fn middle_way(a: [i32; 3], b: [i32; 3]) -> [i32; 2] {
    [a[1], b[1]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_middle_way() {
        assert_eq!(middle_way([1, 2, 3], [4, 5, 6]), [2, 5]);
        assert_eq!(middle_way([7, 7, 7], [3, 8, 0]), [7, 8]);
        assert_eq!(middle_way([5, 2, 9], [1, 4, 5]), [2, 4]);
    }
}
