// https://codingbat.com/prob/p169506
pub fn not_alone<T: AsMut<[i32]>>(mut nums: T, val: i32) -> T {
    let arr = nums.as_mut();

    if arr.len() < 3 {
        return nums;
    }

    for i in 1..arr.len() - 1 {
        if arr[i] == val && arr[i - 1] != val && arr[i + 1] != val {
            arr[i] = arr[i - 1].max(arr[i + 1]);
        }
    }

    nums
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_not_alone() {
        assert_eq!(not_alone([1, 2, 3], 2), [1, 3, 3]);
        assert_eq!(not_alone([1, 2, 3, 2, 5, 2], 2), [1, 3, 3, 5, 5, 2]);
        assert_eq!(not_alone(vec![3, 4], 3), vec![3, 4]);
    }
}
