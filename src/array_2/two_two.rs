// https://codingbat.com/prob/p102145
pub fn two_two<T: AsRef<[i32]>>(nums: T) -> bool {
    let slice = nums.as_ref();
    let len = slice.len();

    for idx in 0..len {
        if slice[idx] == 2 {
            if idx > 0 && slice[idx - 1] == 2 {
                continue;
            }

            if idx < len - 1 && slice[idx + 1] == 2 {
                continue;
            }

            return false;
        }
    }

    true
}

// fn two_two<T: AsRef<[i32]>>(nums: T) -> bool {
//     let mut iter = nums.as_ref().iter();
//
//     let head_iter = iter.by_ref().copied();
//     let head = head_iter.take(2).collect::<Vec<i32>>();
//     match [head.get(0), head.get(1)] {
//         [Some(2), Some(2)] => {},
//         [Some(2), Some(_)] => return false,
//         _ => {}
//     }
//
//     let tail_iter = iter.by_ref().rev().copied();
//     let tail = tail_iter.take(2).collect::<Vec<i32>>();
//     match [tail.get(0), tail.get(1)] {
//         [Some(2), Some(2)] => {},
//         [Some(2), Some(_)] => return false,
//         _ => {}
//     }
//
//     !nums.as_ref().windows(3).any(|w| {
//         match [w[0], w[1], w[2]] {
//             [2, 2, 2] | [2, 2, _] | [_, 2, 2]  => false,
//             [_, 2, _] => true,
//             _ => false
//         }
//     })
//
// }
//
// fn two_two<T: AsRef<[i32]>>(nums: T) -> bool {
//     let slice = nums.as_ref();
//     let len = slice.len();
//
//     if len == 0 {
//         return true;
//     }
//
//     if len == 1 && slice[0] == 2 {
//         return false;
//     }
//
//     if slice[0] == 2 && slice[1] != 2 {
//         return false;
//     }
//
//     if slice[len - 2] != 2 && slice[len - 1] == 2 {
//         return false;
//     }
//
//     for idx in 1..(len - 1) {
//         if slice[idx] == 2 && slice[idx - 1] != 2 && slice[idx + 1] != 2 {
//             return false
//         }
//     }
//
//     true
// }
//
// fn two_two<T: AsRef<[i32]>>(nums: T) -> bool {
//     let slice = nums.as_ref();
//     let len = slice.len();
//
//     for idx in 0..len {
//         if slice[idx] == 2 {
//             let two_left_side = idx > 0 && slice[idx - 1] == 2;
//             let two_rigth_side = idx < len - 1 && slice[idx + 1] == 2;
//
//             if !(two_left_side || two_rigth_side) {
//                 return false;
//             }
//         }
//     }
//
//     true
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_two_two() {
        assert_eq!(two_two([4, 2, 2, 3]), true);
        assert_eq!(two_two(&[2, 2, 4]), true);
        assert_eq!(two_two(vec![2, 2, 4, 2]), false);
    }
}
