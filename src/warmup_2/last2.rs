// https://codingbat.com/prob/p178318
pub fn last2(s: &str) -> usize {
    let mut chars = s.chars();

    let last = chars.next_back();
    let template = [chars.next_back(), last];
    let mut window = [chars.next(), chars.next()];

    let mut result_counter = 0;

    while let [Some(_), Some(_)] = window {
        if template == window {
            result_counter += 1;
        }
        window[0] = window[1];
        window[1] = chars.next();
    }

    result_counter
}

// fn last2(s: &str) -> usize {
//     let mut chars = s.chars();
//
//     let last = chars.next_back();
//     let template = [chars.next_back(), last];
//
//     let mut result_counter = 0;
//
//     if let [Some(_), Some(_)] = template {
//         let mut window = [None, None];
//         while let Some(ch) = chars.next() {
//             window[0] = window[1];
//             window[1] = Some(ch);
//
//             if template == window {
//                 result_counter += 1;
//             }
//         }
//     }
//
//     result_counter
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_last2() {
        assert_eq!(last2("hixxhi"), 1);
        assert_eq!(last2("xaxxaxaxx"), 1);
        assert_eq!(last2("axxxaaxx"), 2);
    }
}
