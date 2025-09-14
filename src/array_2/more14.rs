// https://codingbat.com/prob/p104627
pub fn more14<T: AsRef<[i32]>>(nums: T) -> bool {
    let (count_of_1, count_of_4) = nums.as_ref().iter().fold((0, 0), |(c1, c4), n| match n {
        1 => (c1 + 1, c4),
        4 => (c1, c4 + 1),
        _ => (c1, c4),
    });

    count_of_1 > count_of_4
}

// fn more14<T: AsRef<[i32]>>(nums: T) -> bool {
//     let mut count_of_1 = 0;
//     let mut count_of_4 = 0;
//     nums.as_ref()
//         .iter()
//         .for_each(|n|
//             match n {
//                 1 => count_of_1 += 1,
//                 4 => count_of_4 += 1,
//                 _ => {}
//             }
//         );
//     count_of_1 > count_of_4
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_more14() {
        assert_eq!(more14([1, 4, 1]), true);
        assert_eq!(more14([1, 4, 1, 4]), false);
        assert_eq!(more14([1, 1]), true);
    }
}
