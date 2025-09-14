// https://codingbat.com/prob/p165941
pub fn divides_self(n: u32) -> bool {
    let original = n;
    let mut n = n;

    while n != 0 {
        let digit = n % 10;
        if digit == 0 || original % digit != 0 {
            return false;
        }
        n /= 10;
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_divides_self() {
        assert_eq!(divides_self(128), true);
        assert_eq!(divides_self(12), true);
        assert_eq!(divides_self(120), false);
    }
}
