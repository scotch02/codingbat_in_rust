// https://codingbat.com/prob/p159227
pub fn pos_neg(a: i32, b: i32, negative: bool) -> bool {
    if negative { a < 0 && b < 0 } else { a * b < 0 }
}

// GPT
// fn pos_neg(a: i32, b: i32, negative: bool) -> bool {
//     (negative && a < 0 && b < 0) || (!negative && (a < 0) != (b < 0))
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pos_neg() {
        assert_eq!(pos_neg(1, -1, false), true);
        assert_eq!(pos_neg(-1, 1, false), true);
        assert_eq!(pos_neg(-4, -5, true), true);
    }
}
