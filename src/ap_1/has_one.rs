// https://codingbat.com/prob/p191212
pub fn has_one(n: u32) -> bool {
    let mut n = n;

    while n != 0 {
        if n % 10 == 1 {
            return true;
        }

        n /= 10;
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_has_one() {
        assert_eq!(has_one(10), true);
        assert_eq!(has_one(22), false);
        assert_eq!(has_one(220), false);
    }
}
