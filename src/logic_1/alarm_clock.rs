// https://codingbat.com/prob/p160543
pub fn alarm_clock(day: i32, vacation: bool) -> String {
    match (vacation, day) {
        (true, 0 | 6) => "off".to_string(),
        (true, _) | (false, 0 | 6) => "10:00".to_string(),
        (_, _) => "7:00".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alarm_clock() {
        assert_eq!(alarm_clock(1, false), "7:00");
        assert_eq!(alarm_clock(5, false), "7:00");
        assert_eq!(alarm_clock(0, false), "10:00");
    }
}
