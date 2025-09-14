// https://codingbat.com/prob/p182879
pub fn fix_teen(n: i32) -> i32 {
    if (13..15).contains(&n) || (16 + 1..=19).contains(&n) {
        0
    } else {
        n
    }
}

pub fn no_teen_sum(a: i32, b: i32, c: i32) -> i32 {
    fix_teen(a) + fix_teen(b) + fix_teen(c)
}

// fn fix_teen(n: i32) -> i32 {
//     if n >= 13 && n <= 19 {
//         if n == 15 || n == 16 {
//             n
//         } else {
//             0
//         }
//     } else {
//         n
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_teen_sum() {
        assert_eq!(no_teen_sum(1, 2, 3), 6);
        assert_eq!(no_teen_sum(2, 13, 1), 3);
        assert_eq!(no_teen_sum(2, 1, 14), 3);
    }
}
