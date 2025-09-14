// https://codingbat.com/prob/p172021
use std::cmp::Ordering;

pub fn close_10(a: i32, b: i32) -> i32 {
    let distance_to_10_a = (a - 10).abs();
    let distance_to_10_b = (b - 10).abs();

    match distance_to_10_a.cmp(&distance_to_10_b) {
        Ordering::Less => a,    // a is closer
        Ordering::Greater => b, // b is closer
        Ordering::Equal => 0,   // both are equally close
    }
}

// fn close_10(a: i32, b: i32) -> i32 {
//     let diff_a = (a - 10).abs();
//     let diff_b = (b - 10).abs();
//
//     if diff_a - diff_b < 0 {
//         return a;
//     } else if diff_a - diff_b > 0 {
//         return b;
//     } else {
//         return 0;
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_close_10() {
        assert_eq!(close_10(8, 13), 8);
        assert_eq!(close_10(13, 8), 8);
        assert_eq!(close_10(13, 7), 0);
    }
}
