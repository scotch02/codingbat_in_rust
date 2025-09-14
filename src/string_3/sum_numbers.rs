// https://codingbat.com/prob/p121193
pub fn sum_numbers(s: &str) -> u32 {
    let mut sum = 0;
    let mut current_number = 0;

    for ch in s.chars() {
        if let Some(number) = ch.to_digit(10) {
            current_number = current_number * 10 + number;
        } else {
            sum += current_number;
            current_number = 0;
        }
    }

    sum += current_number;

    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sum_numbers() {
        assert_eq!(sum_numbers("abc123xyz"), 123);
        assert_eq!(sum_numbers("aa11b33"), 44);
        assert_eq!(sum_numbers("7 11"), 18);
    }
}
