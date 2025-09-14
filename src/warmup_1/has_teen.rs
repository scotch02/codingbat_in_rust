// https://codingbat.com/prob/p178986
pub fn has_teen(a: i32, b: i32, c: i32) -> bool {
    // (a >= 13 && a <= 19) || (b >= 13 && b <= 19) || (c >= 13 && c <= 19)
    (13..=19).contains(&a) || (13..=19).contains(&b) || (13..=19).contains(&c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_has_teen() {
        assert_eq!(has_teen(13, 20, 10), true);
        assert_eq!(has_teen(20, 19, 10), true);
        assert_eq!(has_teen(20, 10, 13), true);
        assert_eq!(has_teen(10, 11, 12), false);
    }
}

// GPT

// fn is_teen(n: i32) -> bool {
//     (13..=19).contains(&n)
// }
//
// fn has_teen(a: i32, b: i32, c: i32) -> bool {
//     [a, b, c].iter().any(|&x| is_teen(x))
// }
//
// fn main() {
//     println!("{}", has_teen(13, 20, 10)); // true
//     println!("{}", has_teen(20, 19, 10)); // true
//     println!("{}", has_teen(20, 10, 13)); // true
//     println!("{}", has_teen(10, 11, 12)); // false
// }
