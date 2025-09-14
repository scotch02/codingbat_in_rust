// https://codingbat.com/prob/p185139
pub fn rotate_left_3(arr: [i32; 3]) -> [i32; 3] {
    [arr[1], arr[2], arr[0]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rotate_left_3() {
        assert_eq!(rotate_left_3([1, 2, 3]), [2, 3, 1]);
        assert_eq!(rotate_left_3([5, 11, 9]), [11, 9, 5]);
        assert_eq!(rotate_left_3([7, 0, 0]), [0, 0, 7]);
    }
}
