// https://codingbat.com/prob/p196409
pub fn max_mirror<T: AsRef<[i32]>>(arr: T) -> usize {
    // iterates through all start and end pairs, finds the maximum length
    // of the subsequence that is mirrored left and right,
    // efficient for small inputs, as expected in the problem.

    let arr = arr.as_ref();

    let mut max_len = 0;

    for i in 0..arr.len() {
        for j in 0..arr.len() {
            // all possible pairs of indices i and j in the array

            let mut length = 0;

            while i + length < arr.len() && j >= length // that indices are not out of bounds
                && arr[i + length] == arr[j - length]
            // symmetric elements are equal
            {
                length += 1;
                max_len = max_len.max(length);
            }
        }
    }

    max_len
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_max_mirror() {
        assert_eq!(max_mirror([1, 2, 3, 8, 9, 3, 2, 1]), 3);
        assert_eq!(max_mirror([1, 2, 1, 4]), 3);
        assert_eq!(max_mirror([7, 1, 2, 9, 7, 2, 1]), 2);
    }
}
