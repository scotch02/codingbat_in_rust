// https://codingbat.com/prob/p154137
pub fn not_replace(s: &str) -> String {
    let mut result = String::new();

    let mut chars = s.chars();
    let mut w = [None, chars.next(), chars.next(), chars.next()];

    loop {
        match w {
            [None, Some(ch), None, None] => {
                result.push(ch);
                break;
            }
            [None, Some('i'), Some('s'), None] => {
                result.push_str("is not");
                break;
            }
            [None, Some(ch1), Some(ch2), None] => {
                result.push(ch1);
                result.push(ch2);
                break;
            }
            [None, Some('i'), Some('s'), Some(ch)] if !ch.is_alphabetic() => {
                result.push_str("is not");
                w = [w[3], chars.next(), chars.next(), chars.next()];
            }
            [None, Some(ch), Some(_), Some(_)] => {
                result.push(ch);
                w = [w[2], w[3], chars.next(), chars.next()];
            }
            [Some(ch1), Some('i'), Some('s'), Some(ch2)]
                if !ch1.is_alphabetic() && !ch2.is_alphabetic() =>
            {
                result.push(ch1);
                result.push_str("is not");
                w = [w[3], chars.next(), chars.next(), chars.next()];
            }
            [Some(ch), Some(_), Some(_), Some(_)] => {
                result.push(ch);
                w = [w[1], w[2], w[3], chars.next()];
            }
            [Some(ch), Some('i'), Some('s'), None] if !ch.is_alphabetic() => {
                result.push(ch);
                result.push_str("is not");
                w = [w[3], chars.next(), chars.next(), chars.next()];
            }
            [Some(ch), Some(_), Some(_), None]
            | [Some(ch), Some(_), None, None]
            | [Some(ch), None, None, None] => {
                result.push(ch);
                w = [w[1], w[2], w[3], chars.next()];
            }
            [None, None, None, None] => break,
            _ => unreachable!(),
        }
    }

    result
}

// gpt v1
// fn not_replace(s: &str) -> String {
//     let mut result = String::new();
//     let chars: Vec<char> = s.chars().collect();
//     let len = chars.len();
//     let mut i = 0;
//
//     while i < len {
//         if i + 1 < len && chars[i] == 'i' && chars[i + 1] == 's' {
//             let prev = if i == 0 { None } else { Some(chars[i - 1]) };
//             let next = if i + 2 >= len { None } else { Some(chars[i + 2]) };
//
//             if !prev.map_or(false, |c| c.is_alphabetic()) && !next.map_or(false, |c| c.is_alphabetic()) {
//                 result.push_str("is not");
//                 i += 2;
//                 continue;
//             }
//         }
//
//         result.push(chars[i]);
//         i += 1;
//     }
//
//     result
// }
//
// gpt v2
// fn not_replace(s: &str) -> String {
//     let mut result = String::new();
//     let mut chars = s.chars().peekable();
//
//     let mut prev_char: Option<char> = None;
//
//     while let Some(c) = chars.next() {
//         if c == 'i' {
//             if chars.peek() == Some(&'s') {
//                 let next_pos = {
//                     let mut clone = chars.clone();
//                     clone.next(); // skip 's'
//                     clone.peek().copied()
//                 };
//
//                 let left_ok = prev_char.map_or(true, |ch| !ch.is_alphabetic());
//                 let right_ok = next_pos.map_or(true, |ch| !ch.is_alphabetic());
//
//                 if left_ok && right_ok {
//                     result.push_str("is not");
//                     chars.next(); // consume 's'
//                     prev_char = Some('s');
//                     continue;
//                 }
//             }
//         }
//
//         result.push(c);
//         prev_char = Some(c);
//     }
//
//     result
// }

// gpt v1
// fn not_replace(s: &str) -> String {
//     let mut result = String::new();
//     let chars: Vec<char> = s.chars().collect();
//     let len = chars.len();
//     let mut i = 0;

//     while i < len {
//         if i + 1 < len && chars[i] == 'i' && chars[i + 1] == 's' {
//             let prev = if i == 0 { None } else { Some(chars[i - 1]) };
//             let next = if i + 2 >= len { None } else { Some(chars[i + 2]) };

//             if !prev.map_or(false, |c| c.is_alphabetic()) && !next.map_or(false, |c| c.is_alphabetic()) {
//                 result.push_str("is not");
//                 i += 2;
//                 continue;
//             }
//         }

//         result.push(chars[i]);
//         i += 1;
//     }

//     result
// }

// gpt v2
// fn not_replace(s: &str) -> String {
//     let mut result = String::new();
//     let mut chars = s.chars().peekable();

//     let mut prev_char: Option<char> = None;

//     while let Some(c) = chars.next() {
//         if c == 'i' {
//             if chars.peek() == Some(&'s') {
//                 let next_pos = {
//                     let mut clone = chars.clone();
//                     clone.next(); // skip 's'
//                     clone.peek().copied()
//                 };

//                 let left_ok = prev_char.map_or(true, |ch| !ch.is_alphabetic());
//                 let right_ok = next_pos.map_or(true, |ch| !ch.is_alphabetic());

//                 if left_ok && right_ok {
//                     result.push_str("is not");
//                     chars.next(); // consume 's'
//                     prev_char = Some('s');
//                     continue;
//                 }
//             }
//         }

//         result.push(c);
//         prev_char = Some(c);
//     }

//     result
// }

// fn main() {
//     println!("{}", not_replace("is test")); // "is not test"
//     println!("{}", not_replace("is-is")); // "is not-is not"
//     println!("{}", not_replace("This is right")); // "This is not right"
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_not_replace() {
        assert_eq!(not_replace("is test"), "is not test");
        assert_eq!(not_replace("is-is"), "is not-is not");
        assert_eq!(not_replace("This is right"), "This is not right");
        assert_eq!(not_replace("island"), "island");
        assert_eq!(not_replace("is is is"), "is not is not is not");
        assert_eq!(not_replace("this"), "this");
    }
}
