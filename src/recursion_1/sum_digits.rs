// https://codingbat.com/prob/p163932
pub fn sum_digits_tail(n: u32, acc: u32) -> u32 {
    if n == 0 {
        acc
    } else {
        sum_digits_tail(n / 10, acc + (n % 10))
    }
}

pub fn sum_digits(n: u32) -> u32 {
    sum_digits_tail(n, 0)
}

// fn sum_digits(n: u32) -> u32 {
//     if n == 0 {
//         0
//     } else {
//         (n % 10) + sum_digits(n / 10)
//     }
// }
//
// fn sum_digits(n: u32) -> u32 {
//     match n {
//         0 => 0,
//         _ => (n % 10) + sum_digits(n / 10)
//     }
// }
//
// Rust does not support tail recursion optimization
// (Tail Call Optimization, TCO), but we can manually make
// an optimized version using an additional argument
// for sum accumulation. GENERALLY THIS REQUIRES CLARIFICATION

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sum_digits() {
        assert_eq!(sum_digits(126), 9);
        assert_eq!(sum_digits(49), 13);
        assert_eq!(sum_digits(12), 3);
        assert_eq!(sum_digits(9876), 30);
        assert_eq!(sum_digits(1001), 2);
        assert_eq!(sum_digits(0), 0);
    }
}
