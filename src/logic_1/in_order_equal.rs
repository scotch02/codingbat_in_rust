// https://codingbat.com/prob/p140272
pub fn in_order_equal(a: i32, b: i32, c: i32, equal_ok: bool) -> bool {
    if equal_ok {
        a <= b && b <= c
    } else {
        a < b && b < c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_in_order_equal() {
        assert_eq!(in_order_equal(2, 5, 11, false), true);
        assert_eq!(in_order_equal(5, 7, 6, false), false);
        assert_eq!(in_order_equal(5, 5, 7, true), true);
    }
}
