// https://codingbat.com/prob/p199216
pub fn see_color(s: &str) -> &str {
    if s.starts_with("red") {
        &s[..3]
    } else if s.starts_with("blue") {
        &s[..4]
    } else {
        ""
    }
}

// fn see_color(s: &str) -> String {
//     if s.starts_with("red") {
//         "red".to_string()
//     } else if s.starts_with("blue") {
//         "blue".to_string()
//     } else {
//         "".to_string()
//     }
// }
//
// fn see_color(s: &str) -> &str {
//     if s.starts_with("red") {
//         "red"
//     } else if s.starts_with("blue") {
//         "blue"
//     } else {
//         ""
//     }
// }
//
// fn see_color<'a>(s: &'a str) -> &'a str {
//     if s.starts_with("red") {
//         &s[..3]
//     } else if s.starts_with("blue") {
//         &s[..4]
//     } else {
//         ""
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_see_color() {
        assert_eq!(see_color("redxx"), "red");
        assert_eq!(see_color("xxred"), "");
        assert_eq!(see_color("blueTimes"), "blue");
    }
}
