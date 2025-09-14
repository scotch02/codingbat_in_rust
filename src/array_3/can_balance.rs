// https://codingbat.com/prob/p158767
pub fn can_balance<T: AsRef<[i32]>>(arr: T) -> bool {
    let arr = arr.as_ref();

    let sum = arr.iter().sum::<i32>();

    let mut left_sum = 0;

    for item in arr {
        left_sum += item;
        if left_sum * 2 == sum {
            return true;
        }
    }

    false
}

// fn can_balance<T: AsRef<[i32]>>(arr: T) -> bool {
//     let arr = arr.as_ref();
//
//     let sum = arr.iter().sum::<i32>();
//     if sum % 2 != 0 {
//         return false;
//     }
//     let mut half_sum = sum / 2;
//
//     for item in arr {
//         half_sum -= item;
//         if half_sum == 0 {
//             return true
//         }
//     }
//
//     false
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_can_balance() {
        assert_eq!(can_balance([1, 1, 1, 2, 1]), true);
        assert_eq!(can_balance([2, 1, 1, 2, 1]), false);
        assert_eq!(can_balance([10, 10]), true);
    }
}
