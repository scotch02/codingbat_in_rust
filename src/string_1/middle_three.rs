// https://codingbat.com/prob/p115863
pub fn middle_three(s: &str) -> String {
    let mut chars = s.chars();

    let mut ch1 = '\0';
    let ch2;
    let mut ch3 = '\0';

    loop {
        match (chars.next(), chars.next_back()) {
            (Some(l), Some(r)) => {
                ch1 = l;
                ch3 = r;
            }
            (Some(mid), None) => {
                ch2 = mid;
                break;
            }
            _ => unreachable!(),
        }
    }

    let mut result = String::with_capacity(ch1.len_utf8() + ch2.len_utf8() + ch3.len_utf8());

    result.push(ch1);
    result.push(ch2);
    result.push(ch3);

    result
}

// fn middle_three(s: &str) -> String {
//     let mut chars = s.chars();
//
//     let mut first = None;
//     let mut second = None;
//     let mut third = None;
//
//     loop {
//         match (chars.next(), chars.next_back()) {
//             (Some(x), Some(y)) => {
//                 first = Some(x);
//                 third = Some(y);
//             },
//             (Some(x), None) | (None, Some(x)) => {
//                 second = Some(x);
//                 break;
//             },
//             _ => unreachable!()
//         }
//     }
//
//     let ch1 = first.unwrap();
//     let ch2 = second.unwrap();
//     let ch3 = third.unwrap();
//
//     let mut result = String::with_capacity(ch1.len_utf8() + ch2.len_utf8() + ch3.len_utf8());
//
//     result.push(ch1);
//     result.push(ch2);
//     result.push(ch3);
//
//     result
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_middle_three() {
        assert_eq!(middle_three("Candy"), "and");
        assert_eq!(middle_three("and"), "and");
        assert_eq!(middle_three("solving"), "lvi");
    }
}
