// https://codingbat.com/prob/p100905
pub fn del_del(s: &str) -> String {
    let mut chars = s.chars();

    match (chars.next(), chars.next(), chars.next(), chars.next()) {
        (Some(first), Some('d'), Some('e'), Some('l')) => {
            // If "del" characters are found, collect the remaining string
            let remaining: String = chars.collect();
            format!("{}{}", first, remaining)
        }
        _ => s.to_string(), // if "del" is not found, return the original string
    }
}

// fn del_del(s: &str) -> String {
//     let mut chars = s.chars();
//
//     if let Some(first) = chars.next() {
//         if let Some('d') = chars.next() {
//             if let Some('e') = chars.next() {
//                 if let Some('l') = chars.next() {
//                     // All "del" characters were found
//                     let remaining: String = chars.collect();
//                     return format!("{}{}", first, remaining);
//                 }
//             }
//         }
//     }
//
//     s.to_string() // if "del" is not found, return the original string
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_del_del() {
        assert_eq!(del_del("adelbc"), "abc");
        assert_eq!(del_del("adelHello"), "aHello");
        assert_eq!(del_del("adedbc"), "adedbc");
        assert_eq!(del_del("🚀del_some_thing_else"), "🚀_some_thing_else");
    }
}
