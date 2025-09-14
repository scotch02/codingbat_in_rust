// https://codingbat.com/prob/p105771
pub fn even_odd<T: AsMut<[i32]>>(mut nums: T) -> T {
    let arr = nums.as_mut();

    let mut i = 0;
    let mut j = arr.len().saturating_sub(1);

    while i < j {
        if arr[i] % 2 == 0 {
            i += 1;
            continue;
        }

        if arr[j] % 2 == 1 {
            j = j.saturating_sub(1);
            continue;
        }

        arr.swap(i, j);
    }

    nums
}

// fn even_odd<T: AsMut<[i32]>>(mut nums: T) -> T {
//     let arr = nums.as_mut();
//
//     let mut i = 0;
//     let mut j = arr.len() - 1;
//
//     let mut i_odd = None;
//     let mut j_even = None;
//
//     while i < j {
//         if arr[i] % 2 == 1 {
//             i_odd = Some(i);
//         } else {
//             i_odd = None;
//             i += 1;
//         }
//
//         if arr[j] % 2 == 0 {
//             j_even = Some(j);
//         } else {
//             j_even = None;
//             j -= 1;
//         }
//
//         if let (Some(idx1), Some(idx2)) = (i_odd, j_even) {
//             arr.swap(idx1, idx2);
//         }
//     }
//
//     nums
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_even_odd() {
        assert_eq!(even_odd([1, 0, 1, 0, 0, 1, 1]), [0, 0, 0, 1, 1, 1, 1]);
        assert_eq!(even_odd([3, 3, 2]), [2, 3, 3]);
        assert_eq!(even_odd([2, 2, 2]), [2, 2, 2]);
    }
}
