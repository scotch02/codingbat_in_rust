// https://codingbat.com/prob/p154485
pub fn sum_double(a: i32, b: i32) -> i32 {
    let sum = a + b;
    if a == b { sum * 2 } else { sum }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sum_double() {
        assert_eq!(sum_double(1, 2), 3);
        assert_eq!(sum_double(3, 2), 5);
        assert_eq!(sum_double(2, 2), 8);
    }
}
