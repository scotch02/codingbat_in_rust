// https://codingbat.com/prob/p164144
pub fn post4<T: AsRef<[i32]>>(nums: T) -> Vec<i32> {
    let slice = nums.as_ref();
    if let Some(pos) = slice.iter().rposition(|n| *n == 4) {
        slice[pos + 1..].to_vec()
    } else {
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_post4() {
        assert_eq!(post4([2, 4, 1, 2]), vec![1, 2]);
        assert_eq!(post4(&[4, 1, 4, 2]), vec![2]);
        assert_eq!(post4(vec![4, 4, 1, 2, 3]), vec![1, 2, 3]);
    }
}
