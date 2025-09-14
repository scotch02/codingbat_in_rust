// https://codingbat.com/prob/p105031
pub fn shift_left<T: AsMut<[i32]>>(mut nums: T) -> T {
    let slice = nums.as_mut();
    slice.rotate_left(1);
    nums
}

// fn shift_left<T: AsMut<[i32]>>(mut nums: T) {
//     let slice = nums.as_mut();
//
//     let temp = slice[0];
//     for i in 1..slice.len() {
//         slice[i - 1] = slice[i];
//     }
//     slice[slice.len() - 1] = temp;
//
//     //slice.rotate_left(1);
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shift_left() {
        let mut a = [6, 2, 5, 3];
        assert_eq!(shift_left(&mut a), &[2, 5, 3, 6] as &[_]);

        let mut b = vec![1, 2];
        assert_eq!(shift_left(&mut b), &vec![2, 1]);

        let mut c = [1];
        assert_eq!(shift_left(&mut c), &[1] as &[_]);
    }
}
