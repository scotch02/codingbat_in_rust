// https://codingbat.com/prob/p161642
pub fn back_around(s: &str) -> String {
    let mut result = s.to_string();
    // if let Some((_, last_char)) = s.char_indices().last() {
    //     result.insert(0, last_char);
    //     result.push(last_char)
    // }

    if let Some(last_char) = s.chars().last() {
        result.insert(0, last_char);
        result.push(last_char)
    }

    // match s.chars().last() {
    //     Some(last_char) => {
    //         result.insert(0, last_char);
    //         result.push(last_char);
    //     }
    //     _ => {}
    // }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_back_around() {
        assert_eq!(back_around("cat"), "tcatt");
        assert_eq!(back_around("Hello"), "oHelloo");
        assert_eq!(back_around("a"), "aaa");
        assert_eq!(back_around("👋k👋i👋t👋t👋e👋"), "👋👋k👋i👋t👋t👋e👋👋");
    }
}
