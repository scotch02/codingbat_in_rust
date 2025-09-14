// https://codingbat.com/prob/p110019
pub fn array667<T: AsRef<[i32]>>(arr: T) -> usize {
    let arr = arr.as_ref();
    arr.windows(2)
        .filter(|w| w[0] == 6 && (w[1] == 6 || w[1] == 7))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_array667() {
        assert_eq!(array667([6, 6, 2]), 1);
        assert_eq!(array667([6, 6, 2, 6]), 1);
        assert_eq!(array667([6, 7, 2, 6]), 1);
    }
}
