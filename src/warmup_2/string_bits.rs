// https://codingbat.com/prob/p165666
pub fn string_bits(s: &str) -> String {
    s.chars().step_by(2).collect()
}

// fn string_bits(s: &str) -> String {
//     s.chars().enumerate()
//         .filter(|(idx, _)| idx % 2 == 0)
//         .map(|(_, ch)| ch)
//         .collect()
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_bits() {
        assert_eq!(string_bits("Hello"), "Hlo");
        assert_eq!(string_bits("Hi"), "H");
        assert_eq!(string_bits("Heeololeo"), "Hello");
    }
}
