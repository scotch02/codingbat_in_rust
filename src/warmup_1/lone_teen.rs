// https://codingbat.com/prob/p165701
pub fn lone_teen(a: i32, b: i32) -> bool {
    // let a_teen = a >= 13 && a <= 19;
    let a_teen = (13..=19).contains(&a);
    // let b_teen = b >= 13 && b <= 19;
    let b_teen = (13..=19).contains(&b);

    a_teen != b_teen
}

// fn lone_teen(a: i32, b: i32) -> bool {
//     (a >= 13 && a <= 19)            // a_teen
//         != (b >= 13 && b <= 19)     // b_teen
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lone_teen() {
        assert_eq!(lone_teen(13, 99), true);
        assert_eq!(lone_teen(21, 19), true);
        assert_eq!(lone_teen(13, 13), false);
    }
}
