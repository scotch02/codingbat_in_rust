// https://codingbat.com/prob/p139075
pub fn has_bad(s: &str) -> bool {
    // if s.get(0..3) == Some("bad") {
    //     return true
    // }

    if s.starts_with("bad") {
        return true;
    }

    let mut chars = s.chars();
    chars.next();
    if let (Some('b'), Some('a'), Some('d')) = (chars.next(), chars.next(), chars.next()) {
        return true;
    }

    false
}

// fn has_bad(s: &str) -> bool {
//     if s.get(0..3) == Some("bad") {
//         return true
//     }
//
//     if s.starts_with("bad") {
//         return true
//     }
//
//     let mut chars = s.chars();
//     chars.next();
//     if let (Some('b'), Some('a'), Some('d')) = (chars.next(), chars.next(), chars.next()) {
//         return true
//     }
//
//     false
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_has_bad() {
        assert_eq!(has_bad("badxx"), true);
        assert_eq!(has_bad("xbadxx"), true);
        assert_eq!(has_bad("xxbadxx"), false);
        assert_eq!(has_bad("😊badxx"), true);
    }
}
