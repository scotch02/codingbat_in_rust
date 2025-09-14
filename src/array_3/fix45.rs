// https://codingbat.com/prob/p125819
pub fn fix45<T: AsRef<[i32]>>(arr: T) -> Vec<i32> {
    let mut result = Vec::from(arr.as_ref());

    let mut j = 0;
    for i in 0..result.len() {
        if result[i] == 4 {
            while result[j] != 5 || (j > 0 && result[j - 1] == 4) {
                j += 1
            }
            result.swap(i + 1, j)
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fix45() {
        assert_eq!(fix45([5, 4, 9, 4, 9, 5]), vec![9, 4, 5, 4, 5, 9]);
        assert_eq!(fix45([1, 4, 1, 5]), vec![1, 4, 5, 1]);
        assert_eq!(fix45([1, 4, 1, 5, 5, 4, 1]), vec![1, 4, 5, 1, 1, 4, 5]);
    }
}
