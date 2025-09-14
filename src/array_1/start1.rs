// https://codingbat.com/prob/p109660
pub fn start1(a: &[i32], b: &[i32]) -> i32 {
    (a.first() == Some(&1)) as i32 + (b.first() == Some(&1)) as i32
}

// fn start1(a: &[i32], b: &[i32]) -> i32 {
//     match (a.first(),b.first()) {
//         (Some(1), Some(1)) => {
//             return 2
//         }
//         (Some(1), _) => {
//             return 1
//         }
//         (_, Some(1)) => {
//             return 1
//         }
//         (_, _) => {
//             return 0
//         }
//     }
// }
//
// fn start1(a: &[i32], b: &[i32]) -> i32 {
//     match (a.first() == Some(&1) ,b.first() == Some(&1)) {
//         (true, true) => 2,
//         (true, false) | (false, true) => 1,
//         (false, false) => 0
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_start1() {
        assert_eq!(start1(&[1, 2, 3], &[1, 3]), 2);
        assert_eq!(start1(&[7, 2, 3], &[1]), 1);
        assert_eq!(start1(&[1, 2], &[]), 1);
    }
}
