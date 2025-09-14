// https://codingbat.com/prob/p137188
pub fn make_last(nums: &[i32]) -> Vec<i32> {
    let mut result = vec![0; nums.len() * 2];
    if let Some(&last) = nums.last() {
        *result.last_mut().unwrap() = last;
    }
    result
}

// fn make_last(nums: &[i32]) -> Vec<i32> {
//     let mut result = vec![0; nums.len() * 2];
//     let last_index = result.len() - 1;
//     result[last_index] = nums[nums.len() - 1];
//     result
// }
//
// fn make_last(nums: &[i32]) -> Vec<i32> {
//     let mut result = vec![0; nums.len() * 2];
//     result.last_mut().map(|x| *x = *nums.last().unwrap());
//     result
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_make_last() {
        assert_eq!(make_last(&[4, 5, 6]), vec![0, 0, 0, 0, 0, 6]);
        assert_eq!(make_last(&[1, 2]), vec![0, 0, 0, 2]);
        assert_eq!(make_last(&[3]), vec![0, 3]);
    }
}
