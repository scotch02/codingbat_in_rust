// https://codingbat.com/prob/p130788
pub fn lucky_sum(a: i32, b: i32, c: i32) -> i32 {
    if a == 13 {
        0
    } else if b == 13 {
        a
    } else if c == 13 {
        a + b
    } else {
        a + b + c
    }
}

// fn lucky_sum(a: i32, b: i32, c: i32) -> i32 {
//     let mut sum = 0;
//
//     for arg in [a, b, c] {
//         if arg == 13 {
//             break;
//         }
//         sum += arg;
//     }
//
//     sum
// }
//
// fn lucky_sum(a: i32, b: i32, c: i32) -> i32 {
//     if a == 13 {
//         return 0;
//     }
//
//     if b == 13 {
//         return a;
//     }
//
//     if c == 13 {
//         return a + b;
//     }
//
//     a + b + c
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lucky_sum() {
        assert_eq!(lucky_sum(1, 2, 3), 6);
        assert_eq!(lucky_sum(1, 2, 13), 3);
        assert_eq!(lucky_sum(1, 13, 3), 1);
    }
}
