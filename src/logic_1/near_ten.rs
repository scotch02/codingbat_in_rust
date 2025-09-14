// https://codingbat.com/prob/p193613
// matches!(expr, pattern) simply returns true if expr matches pattern,
// and false otherwise
pub fn near_ten(n: u32) -> bool {
    matches!(n % 10, 0..=2 | 8..=9)
}

// fn near_ten(n: u32) -> bool {
//     let r = n % 10;
//     r <= 2 || r >= 8
// }
//
// fn near_ten(n: u32) -> bool {
//     match n % 10 {
//         0..=2 | 8..=9 => true,
//         _ => false,
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_near_ten() {
        assert_eq!(near_ten(12), true);
        assert_eq!(near_ten(17), false);
        assert_eq!(near_ten(19), true);
    }
}
