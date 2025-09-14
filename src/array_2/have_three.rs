// https://codingbat.com/prob/p109783
pub fn have_three<T: AsRef<[i32]>>(nums: T) -> bool {
    let mut prev = i32::MAX;
    let mut count3 = 0;
    for &n in nums.as_ref() {
        if n == 3 {
            count3 += 1;
            if prev == 3 {
                return false;
            }
        }
        prev = n;
    }
    count3 == 3
}

// fn have_three<T: AsRef<[i32]>>(nums: T) -> bool {
//     let next3 = nums.as_ref().windows(2).any(|w| w[0] == 3 && w[1] == 3);
//     if next3 {
//         return false;
//     }
//     nums.as_ref().iter().filter(|n| **n == 3).count() == 3
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_have_three() {
        assert_eq!(have_three([3, 1, 3, 1, 3]), true);
        assert_eq!(have_three(&[3, 1, 3, 3]), false);
        assert_eq!(have_three(vec![3, 4, 3, 3, 4]), false);
    }
}
