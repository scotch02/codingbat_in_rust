// https://codingbat.com/prob/p120633
pub fn green_ticket(a: i32, b: i32, c: i32) -> i32 {
    match (a == b, b == c, a == c) {
        (true, true, true) => 20,
        (true, _, _) | (_, true, _) | (_, _, true) => 10,
        _ => 0,
    }
}

// fn green_ticket(a: i32, b: i32, c: i32) -> i32 {
//     if a == b && b == c {
//         20
//     } else if a == b || b == c || a == c {
//         10
//     } else {
//         0
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_green_ticket() {
        assert_eq!(green_ticket(1, 2, 3), 0);
        assert_eq!(green_ticket(2, 2, 2), 20);
        assert_eq!(green_ticket(1, 1, 2), 10);
    }
}
