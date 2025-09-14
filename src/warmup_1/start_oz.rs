// https://codingbat.com/prob/p199720
pub fn start_oz(s: &str) -> String {
    let mut iter = s.chars();
    let first = iter.next();
    let second = iter.next();

    match (first, second) {
        (Some('o'), Some('z')) => "oz".to_string(),
        (Some('o'), _) => "o".to_string(),
        (_, Some('z')) => "z".to_string(),
        _ => String::new(),
    }
}

// fn start_oz(s: &str) -> String {
//     let mut result = String::new();
//     let mut iter = s.chars().take(2);
//     if let Some('o') = iter.next() {
//         result.push('o');
//     }
//     if let Some('z') = iter.next() {
//         result.push('z');
//     }
//     result
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_start_oz() {
        assert_eq!(start_oz("ozymandias"), "oz");
        assert_eq!(start_oz("bzoo"), "z");
        assert_eq!(start_oz("oxx"), "o");
    }
}
