// https://codingbat.com/prob/p192383
pub fn count_8_tail(acc: u32, n: u32) -> u32 {
    if n == 0 {
        acc
    } else if n % 100 == 88 {
        count_8_tail(acc + 2, n / 10)
    } else if n % 10 == 8 {
        count_8_tail(acc + 1, n / 10)
    } else {
        count_8_tail(acc, n / 10)
    }
}

pub fn count_8(n: u32) -> u32 {
    count_8_tail(0, n)
}

// fn count_8(n: u32) -> u32 {
//     if n == 0 {
//         0
//     } else if n % 100 == 88 {
//         2 + count_8(n / 10)
//     } else if n % 10 == 8 {
//         1 + count_8(n / 10)
//     } else {
//         count_8(n / 10)
//     }
// }

// fn count_8_iter(mut n: u32) -> u32 {
//     let mut count = 0;
//     while n > 0 {
//         if n % 100 == 88 {
//             count += 2;
//         }
//         n /= 10;
//     }
//     count
// }

// fn count_8(n: u32) -> u32 {
//     count_8_iter(n)
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_8() {
        assert_eq!(count_8(8), 1);
        assert_eq!(count_8(818), 2);
        assert_eq!(count_8(8818), 4);
    }
}
