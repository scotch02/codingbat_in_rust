// https://codingbat.com/prob/p159339
pub fn fix34<T: AsRef<[i32]>>(arr: T) -> Vec<i32> {
    let mut result = Vec::from(arr.as_ref());

    let mut j = 0;
    for i in 0..result.len() {
        if result[i] == 3 {
            while result[j] != 4 {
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
    fn test_fix34() {
        assert_eq!(fix34([1, 3, 1, 4]), vec![1, 3, 4, 1]);
        assert_eq!(fix34([1, 3, 1, 4, 4, 3, 1]), vec![1, 3, 4, 1, 1, 3, 4]);
        assert_eq!(fix34([3, 2, 2, 4]), vec![3, 4, 2, 2]);
    }
}
