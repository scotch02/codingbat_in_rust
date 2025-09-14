// https://codingbat.com/prob/p115384
pub fn max_mod5(a: i32, b: i32) -> i32 {
    if a == b {
        0
    } else if a % 5 == b % 5 {
        a.min(b)
    } else {
        a.max(b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_max_mod5() {
        assert_eq!(max_mod5(2, 3), 3);
        assert_eq!(max_mod5(6, 2), 6);
        assert_eq!(max_mod5(3, 2), 3);
    }
}
