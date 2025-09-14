// https://codingbat.com/prob/p170833
pub fn red_ticket(a: i32, b: i32, c: i32) -> i32 {
    match (a, b, c) {
        (2, 2, 2) => 10,
        (1, 1, 1) | (0, 0, 0) => 5,
        _ if a != b && a != c => 1,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_red_ticket() {
        assert_eq!(red_ticket(2, 2, 2), 10);
        assert_eq!(red_ticket(2, 2, 1), 0);
        assert_eq!(red_ticket(0, 0, 0), 5);
    }
}
