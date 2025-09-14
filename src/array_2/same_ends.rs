// https://codingbat.com/prob/p134300
pub fn same_ends<T: AsRef<[i32]>>(nums: T, len: usize) -> bool {
    let slice = nums.as_ref();
    slice[..len] == slice[slice.len() - len..]
}

// fn same_ends<T: AsRef<[i32]>>(nums: T, len: usize) -> bool {
//     let items = nums.as_ref();
//     let items_len = items.len();
//
//     for i in 0..len {
//         if items[i] != items[items_len - len + i] {
//             return false;
//         }
//     }
//
//     true
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_same_ends() {
        assert_eq!(same_ends([5, 6, 45, 99, 13, 5, 6], 1), false);
        assert_eq!(same_ends(&[5, 6, 45, 99, 13, 5, 6], 2), true);
        assert_eq!(same_ends(vec![5, 6, 45, 99, 13, 5, 6], 3), false);
    }
}
