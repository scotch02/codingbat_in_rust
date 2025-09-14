// https://codingbat.com/prob/p154188
pub fn in_order(a: i32, b: i32, c: i32, b_ok: bool) -> bool {
    // if !b_ok {
    //     b > a && c > b
    // } else {
    //     c > b
    // }

    c > b && (b_ok || b > a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_in_order() {
        assert_eq!(in_order(1, 2, 4, false), true);
        assert_eq!(in_order(1, 2, 1, false), false);
        assert_eq!(in_order(1, 1, 2, true), true);
    }
}
