// https://codingbat.com/prob/p186753
pub fn round10(n: u32) -> u32 {
    let rem = n % 10;
    n - rem + if rem < 5 { 0 } else { 10 }
}

pub fn round_sum(a: u32, b: u32, c: u32) -> u32 {
    round10(a) + round10(b) + round10(c)
}

// fn round10(n: u32) -> u32 {
//     if (0..5).contains(&(n % 10)) {
//         n - (n % 10)
//     } else {
//         n - (n % 10) + 10
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_round_sum() {
        assert_eq!(round_sum(16, 17, 18), 60);
        assert_eq!(round_sum(12, 13, 14), 30);
        assert_eq!(round_sum(6, 4, 4), 10);
    }
}
