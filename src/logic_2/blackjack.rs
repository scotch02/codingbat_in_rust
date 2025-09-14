// https://codingbat.com/prob/p117019
pub fn blackjack(a: u32, b: u32) -> u32 {
    let a_distance = 21u32.checked_sub(a);
    let b_distance = 21u32.checked_sub(b);

    match (a_distance, b_distance) {
        (Some(a_dist_val), Some(b_dist_val)) => {
            if a_dist_val < b_dist_val {
                a
            } else {
                b
            }
        }
        (Some(_), None) => a,
        (None, Some(_)) => b,
        (None, None) => 0,
    }
}

// fn blackjack(a: u32, b: u32) -> u32 {
//     let a_valid = if a > 21 { 0 } else { a };
//     let b_valid = if b > 21 { 0 } else { b };
//     a_valid.max(b_valid)
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blackjack() {
        assert_eq!(blackjack(19, 21), 21);
        assert_eq!(blackjack(21, 19), 21);
        assert_eq!(blackjack(19, 22), 19);
    }
}
