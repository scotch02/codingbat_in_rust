// https://codingbat.com/prob/p197720
pub fn left2(s: &str) -> String {
    let mut chars = s.chars();
    let prefix: String = (&mut chars).take(2).collect();
    let suffix: String = chars.collect();
    format!("{}{}", suffix, prefix)
}

// fn left2(s: &str) -> String {
//     let chars1 = s.chars();
//     let chars2 = chars1.clone();
//
//     format!(
//         "{}{}",
//         chars1.skip(2).collect::<String>(),
//         chars2.take(2).collect::<String>()
//     )
// }

// fn left2(s: &str) -> String {
//     let mut chars = s.chars();
//     let prefix: String = chars.by_ref().take(2).collect();
//     let suffix: String = chars.collect();
//     format!("{}{}", suffix, prefix)
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_left2() {
        assert_eq!(left2("Hello"), "lloHe");
        assert_eq!(left2("java"), "vaja");
        assert_eq!(left2("Hi"), "Hi");
    }
}
