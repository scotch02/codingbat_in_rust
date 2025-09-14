// https://codingbat.com/prob/p193817
pub fn count_clumps<T: AsRef<[i32]>>(arr: T) -> usize {
    let arr = arr.as_ref();
    let mut count = 0;
    let mut in_clump = false;

    for idx in 1..arr.len() {
        if arr[idx - 1] == arr[idx] {
            if !in_clump {
                count += 1;
                in_clump = true;
            }
        } else {
            in_clump = false;
        }
    }

    count
}

// fn count_clumps<T: AsRef<[i32]>>(arr: T) -> usize {
//     let arr = arr.as_ref();
//     let len = arr.len();
//
//     if len < 2 {
//         return 0
//     }
//
//     let mut count = 0;
//
//     let mut idx = 1;
//     let mut prev = arr[0];
//     let mut in_clump = false;
//
//     while idx < len {
//         if prev == arr[idx] {
//             if !in_clump {
//                 count += 1;
//                 in_clump = true;
//             }
//         } else {
//             in_clump = false;
//         }
//         prev = arr[idx];
//         idx += 1;
//     }
//
//     count
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_clumps() {
        assert_eq!(count_clumps([1, 2, 2, 3, 4, 4]), 2);
        assert_eq!(count_clumps([1, 1, 2, 1, 1]), 2);
        assert_eq!(count_clumps([1, 1, 1, 1, 1]), 1);
    }
}
