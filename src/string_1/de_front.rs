// https://codingbat.com/prob/p110141
pub fn de_front(s: &str) -> String {
    let mut chars = s.chars();
    let mut result = String::with_capacity(s.len());

    if let Some(c1) = chars.next()
        && c1 == 'a'
    {
        result.push(c1);
    }

    if let Some(c2) = chars.next()
        && c2 == 'b'
    {
        result.push(c2);
    }

    result.extend(chars);
    result
}

// fn de_front(s: &str) -> String {
//     let mut chars = s.chars();
//     let mut new_front = Vec::with_capacity(2);
//
//     if let Some('a') = chars.next() {
//         new_front.push('a');
//     }
//
//     if let Some('b') = chars.next() {
//         new_front.push('b');
//     }
//
//     new_front.into_iter().chain(chars).collect::<String>()
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_de_front() {
        assert_eq!(de_front("Hello"), "llo");
        assert_eq!(de_front("java"), "va");
        assert_eq!(de_front("away"), "aay");
    }
}
