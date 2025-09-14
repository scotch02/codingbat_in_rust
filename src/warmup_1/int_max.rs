// https://codingbat.com/prob/p101887
pub fn int_max(a: i32, b: i32, c: i32) -> i32 {
    *[a, b, c].iter().max().unwrap_or(&i32::MIN)
}

// fn int_max(a: i32, b: i32, c: i32) -> i32 {
//     let mut max = i32::MIN;
//     [a, b, c].iter().for_each(|&x| if x > max {max = x});
//     max
// }
//
// fn int_max(a: i32, b: i32, c: i32) -> i32 {
//     match [a, b, c].iter().max() {
//         Some(&m) => {
//             return m
//         }
//         _ => {
//             return i32::MIN
//         }
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_int_max() {
        assert_eq!(int_max(1, 2, 3), 3);
        assert_eq!(int_max(1, 3, 2), 3);
        assert_eq!(int_max(3, 2, 1), 3);
    }
}
