// https://codingbat.com/prob/p196976
pub fn without_ten<T: AsMut<[i32]>>(mut nums: T) -> T {
    let arr = nums.as_mut();

    let mut write_idx = 0;

    for idx in 0..arr.len() {
        if arr[idx] != 10 {
            arr[write_idx] = arr[idx];
            write_idx += 1;
        }
    }

    //for idx in write_idx..arr.len() {
    for item in arr.iter_mut().skip(write_idx) {
        *item = 0;
    }

    nums
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_without_ten() {
        assert_eq!(without_ten([1, 10, 10, 2]), [1, 2, 0, 0]);
        assert_eq!(without_ten([10, 2, 10]), [2, 0, 0]);
        assert_eq!(without_ten([1, 99, 10]), [1, 99, 0]);
        assert_eq!(without_ten([1, 2, 10, 3, 4]), [1, 2, 3, 4, 0]);
    }
}
