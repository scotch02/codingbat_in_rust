// https://codingbat.com/prob/p162477
pub fn the_end(s: &str, front: bool) -> String {
    match front {
        true => s.chars().next(),
        false => s.chars().next_back(),
    }
    .expect("Input string should be not empty!")
    .to_string()
}

// fn the_end(s: &str, front: bool) -> String {
//     fn the_end(s: &str, front: bool) -> String {
//         if front {
//             s.chars()
//                 .next()
//                 .unwrap_or_else(|| panic!("Input string should be not empty!"))
//                 .to_string()
//         } else {
//             s.chars()
//                 .next_back()
//                 .unwrap_or_else(|| panic!("Input string should be not empty!"))
//                 .to_string()
//         }
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_the_end() {
        assert_eq!(the_end("Hello", true), "H");
        assert_eq!(the_end("Hello", false), "o");
        assert_eq!(the_end("oh", true), "o");
    }
}
