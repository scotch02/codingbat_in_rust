// https://codingbat.com/prob/p159612
pub fn old35(n: u32) -> bool {
    // (n % 3 == 0) != (n % 5 == 0)
    (n % 3 == 0) ^ (n % 5 == 0) // ^ - XOR
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_old35() {
        assert_eq!(old35(3), true);
        assert_eq!(old35(10), true);
        assert_eq!(old35(15), false);
    }
}
