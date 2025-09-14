// https://codingbat.com/prob/p192267
pub fn blue_ticket(a: i32, b: i32, c: i32) -> i32 {
    let sum_ab = a + b;
    let sum_bc = b + c;
    let sum_ac = a + c;

    if sum_ab == 10 || sum_bc == 10 || sum_ac == 10 {
        10
    } else if sum_ab == sum_bc + 10 || sum_ab == sum_ac + 10 {
        5
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blue_ticket() {
        assert_eq!(blue_ticket(9, 1, 0), 10);
        assert_eq!(blue_ticket(9, 2, 0), 0);
        assert_eq!(blue_ticket(6, 1, 4), 10);
    }
}
