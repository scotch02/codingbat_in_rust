// https://codingbat.com/prob/p101409
pub fn count_7_tail(acc: u32, n: u32) -> u32 {
    match n {
        0 => acc,
        _ => count_7_tail((n % 10 == 7) as u32 + acc, n / 10),
    }
}

pub fn count_7(n: u32) -> u32 {
    count_7_tail(0, n)
}

// fn count_7(n: u32) -> u32 {
//     if n == 0 {
//         0
//     } else {
//         (n % 10 == 7) as u32 + count_7(n / 10)
//     }
// }
//
// fn count_7(n: u32) -> u32 {
//     match n {
//         0 => 0,
//         _ => (n % 10 == 7) as u32 + count_7(n / 10)
//     }
// }
//
// fn count_7_iter(mut n: u32) -> u32 {
//     let mut count = 0;
//     while n > 0 {
//         if n % 10 == 7 {
//             count += 1;
//         }
//         n /= 10;
//     }
//     count
// }
//
// fn count_7(n: u32) -> u32 {
//     count_7_iter(n)
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_7() {
        assert_eq!(count_7(717), 2);
        assert_eq!(count_7(7), 1);
        assert_eq!(count_7(123), 0);
    }
}
