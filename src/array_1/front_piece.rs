// https://codingbat.com/prob/p142455
pub fn front_piece(nums: &[i32]) -> Vec<i32> {
    nums.get(0..2).unwrap_or(nums).to_vec()
}

// fn front_piece(nums: &[i32]) -> Vec<i32> {
//     match (nums.get(0), nums.get(1)) {
//         (Some(&first), Some(&second)) => vec![first, second],
//         (_, _) => nums.to_vec()
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_front_piece() {
        assert_eq!(front_piece(&[1, 2, 3]), vec![1, 2]);
        assert_eq!(front_piece(&[1, 2]), vec![1, 2]);
        assert_eq!(front_piece(&[1]), vec![1]);
    }
}
