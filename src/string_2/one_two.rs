// https://codingbat.com/prob/p122943
pub fn one_two(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let mut chars = s.chars();

    while let (Some(a), Some(b), Some(c)) = (chars.next(), chars.next(), chars.next()) {
        result.push(b);
        result.push(c);
        result.push(a);
    }

    result
}

// fn one_two(s: &str) -> String {
//     let mut result = String::with_capacity(s.len());
//
//     let mut chars = s.chars();
//
//     loop {
//         let buffer = [chars.next(), chars.next(), chars.next()];
//
//         if buffer[0] == None || buffer[1] == None || buffer[2] == None {
//             break;
//         }
//
//         result.push(buffer[1].unwrap());
//         result.push(buffer[2].unwrap());
//         result.push(buffer[0].unwrap());
//     }
//
//     result
// }
//
// fn one_two(s: &str) -> String {
//     let mut result = String::with_capacity(s.len());
//
//     let mut chars = s.chars();
//
//     loop {
//         match [chars.next(), chars.next(), chars.next()] {
//             [Some(a), Some(b), Some(c)] => {
//                 result.push(b);
//                 result.push(c);
//                 result.push(a);
//             },
//             _ => break
//         }
//     }
//
//     result
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_one_two() {
        assert_eq!(one_two("abc"), "bca");
        assert_eq!(one_two("tca"), "cat");
        assert_eq!(one_two("tcagdo"), "catdog");
    }
}
