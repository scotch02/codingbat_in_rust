// https://codingbat.com/prob/p192082
pub fn icy_hot(temp1: i32, temp2: i32) -> bool {
    (temp1 < 0 && temp2 > 100) || (temp1 > 100 && temp2 < 0)
}

// GPT
// fn icy_hot(temp1: i32, temp2: i32) -> bool {
//     (temp1 - 100) * (temp2 + 1) < 0
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_icy_hot() {
        assert_eq!(icy_hot(120, -1), true);
        assert_eq!(icy_hot(-1, 120), true);
        assert_eq!(icy_hot(2, 120), false);
    }
}
