// https://codingbat.com/prob/p158888
pub fn power_n_tail(acc: u32, base: u32, n: u32) -> u32 {
    if n == 0 {
        acc
    } else {
        power_n_tail(acc * base, base, n - 1)
    }
}

pub fn power_n(base: u32, n: u32) -> u32 {
    power_n_tail(1, base, n)
}

// fn power_n(base: u32, n: u32) -> u32 {
//     if n == 1 {
//         base
//     } else {
//         base * power_n(base, n - 1)
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_power_n() {
        assert_eq!(power_n(3, 1), 3);
        assert_eq!(power_n(3, 2), 9);
        assert_eq!(power_n(3, 3), 27);
    }
}
