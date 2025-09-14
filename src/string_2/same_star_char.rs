// https://codingbat.com/prob/p194491
pub fn same_star_char(s: &str) -> bool {
    let mut chars = s.chars();
    let mut w = [chars.next(), chars.next(), chars.next()];

    while w[2].is_some() {
        if let [Some(a), Some('*'), Some(b)] = w
            && a != b
        {
            return false;
        }

        w[0] = w[1];
        w[1] = w[2];
        w[2] = chars.next();
    }

    true
}

// fn same_star_char(s: &str) -> bool {
//     let mut chars = s.chars();
//
//     let mut w = [chars.next(), chars.next(), chars.next()];
//     match w {
//         [None, None, None] => return true,
//         [Some(_), None, None] => return true,
//         [Some(_), Some('*'), None] => return false,
//         _ => {}
//     }
//
//     loop {
//         match w {
//             [Some(ch1), Some('*'), Some(ch2)] if ch1 != ch2 => return false,
//             [Some(_), Some(_), None] => break,
//             _ => {}
//         }
//
//         w[0] = w[1];
//         w[1] = w[2];
//         w[2] = chars.next();
//     }
//
//     true
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_same_star_char() {
        assert_eq!(same_star_char("xy*yzz"), true);
        assert_eq!(same_star_char("xy*zzz"), false);
        assert_eq!(same_star_char("*xa*az"), true);
    }
}
