// https://codingbat.com/prob/p187050
pub fn zero_max<T: AsMut<[i32]>>(mut nums: T) -> T {
    let arr = nums.as_mut();
    let len = arr.len();

    let mut max_right_odd = None;

    for i in (0..len).rev() {
        if arr[i] % 2 == 1 {
            if let Some(val) = max_right_odd {
                max_right_odd = Some(arr[i].max(val));
            } else {
                max_right_odd = Some(arr[i]);
            }
        } else if arr[i] == 0
            && let Some(val) = max_right_odd
        {
            arr[i] = val;
        }
    }

    nums
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero_max() {
        assert_eq!(zero_max([0, 5, 0, 3]), [5, 5, 3, 3]);
        assert_eq!(zero_max(vec![0, 4, 0, 3]), vec![3, 4, 3, 3]);
        assert_eq!(zero_max([0, 1, 0]), [1, 1, 0]);
    }
}
