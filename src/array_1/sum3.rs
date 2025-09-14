// https://codingbat.com/prob/p175763
pub fn sum3(nums: &[i32; 3]) -> i32 {
    nums[0] + nums[1] + nums[2]
}

// fn sum3(nums: &[i32]) -> i32 {
//     let mut sum = 0;
//     for n in nums {
//         sum += n;
//     }
//     sum
// }
//
// fn sum3(nums: &[i32]) -> i32 {
//     let mut sum = 0;
//     nums.iter().for_each(|x| sum += x);
//     sum
// }
//
// fn sum3(nums: &[i32]) -> i32 {
//     nums.iter().fold(0, |acc, &x| acc + x)
// }
//
// fn sum3(nums: &[i32]) -> i32 {
//     nums.iter().sum()
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sum3() {
        assert_eq!(sum3(&[1, 2, 3]), 6);
        assert_eq!(sum3(&[5, 11, 2]), 18);
        assert_eq!(sum3(&[7, 0, 0]), 7);
    }
}

// fn sum3(nums: [i32; 3]) -> i32 {
//     nums[0] + nums[1] + nums[2]
// }
//
// fn main() {
//     println!("{}", sum3([1, 2, 3])); // 6
//     println!("{}", sum3([5, 11, 2])); // 18
//     println!("{}", sum3([7, 0, 0])); // 7
// }
