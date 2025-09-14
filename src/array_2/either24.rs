// https://codingbat.com/prob/p191878
pub fn either24<T: AsRef<[i32]>>(nums: T) -> bool {
    let mut contains_22 = false;
    let mut contains_44 = false;

    for w in nums.as_ref().windows(2) {
        match w {
            [2, 2] => {
                if contains_44 {
                    return false;
                }
                contains_22 = true;
            }
            [4, 4] => {
                if contains_22 {
                    return false;
                }
                contains_44 = true
            }
            _ => {}
        }
    }

    contains_22 || contains_44
}

// fn either24<T: AsRef<[i32]>>(nums: T) -> bool {
//     let items = nums.as_ref();
//
//     let mut contains_2_next_2 = false;
//     let mut contains_4_next_4 = false;
//
//     for idx in 0..items.len().saturating_sub(1) {
//
//         if items[idx] == 2 && items[idx + 1] == 2 {
//             contains_2_next_2 = true;
//         } else if items[idx] == 4 && items[idx + 1] == 4 {
//             contains_4_next_4 = true;
//         }
//
//         if contains_2_next_2 && contains_4_next_4 {
//             return false;
//         }
//     }
//
//     contains_2_next_2 || contains_4_next_4
// }
//
// fn either24<T: AsRef<[i32]>>(nums: T) -> bool {
//     let mut contains_22 = false;
//     let mut contains_44 = false;
//
//     for w in nums.as_ref().windows(2) {
//         match w {
//             [2, 2] => contains_22 = true,
//             [4, 4] => contains_44 = true,
//             _ => {}
//         }
//     }
//
//     contains_22 ^ contains_44
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_either24() {
        assert_eq!(either24([1, 2, 2]), true);
        assert_eq!(either24(&[4, 4, 1]), true);
        assert_eq!(either24(vec![4, 4, 1, 2, 2]), false);
    }
}
