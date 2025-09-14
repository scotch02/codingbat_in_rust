// https://codingbat.com/prob/p143825
pub fn non_start(a: &str, b: &str) -> String {
    format!(
        "{}{}",
        a.chars().skip(1).collect::<String>(),
        b.chars().skip(1).collect::<String>()
    )
}

// fn non_start(a: &str, b: &str) -> String {
//     let mut a_chars = a.chars();
//     let mut b_chars = b.chars();
//
//     a_chars.next();
//     b_chars.next();
//
//     format!("{}{}", a_chars.collect::<String>(), b_chars.collect::<String>())
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_non_start() {
        assert_eq!(non_start("Hello", "There"), "ellohere");
        assert_eq!(non_start("java", "code"), "avaode");
        assert_eq!(non_start("shotl", "java"), "hotlava");
    }
}
