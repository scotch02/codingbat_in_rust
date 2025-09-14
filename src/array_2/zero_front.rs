// https://codingbat.com/prob/p193753
pub fn zero_front<T: AsMut<[i32]>>(mut nums: T) -> T {
    let arr = nums.as_mut();

    let mut next_zero_idx = 0;

    for idx in 0..arr.len() {
        if arr[idx] == 0 {
            arr.swap(next_zero_idx, idx);
            next_zero_idx += 1;
        }
    }

    nums
}

// fn zero_front<T: AsRef<[i32]>>(nums: T) -> Vec<i32> {
//     let arr = nums.as_ref();
//     let mut result = Vec::with_capacity(arr.len());
//
//     result.extend(arr.iter().filter(|&&x| x == 0));
//     result.extend(arr.iter().filter(|&&x| x != 0));
//
//     result
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero_front() {
        assert_eq!(zero_front([1, 0, 0, 1]), [0, 0, 1, 1]);
        assert_eq!(zero_front(vec![0, 1, 1, 0, 1]), vec![0, 0, 1, 1, 1]);
        assert_eq!(zero_front([1, 0]), [0, 1]);
    }
}
