// https://codingbat.com/prob/p132134
pub fn in_30_50(a: i32, b: i32) -> bool {
    let in_30_40 = |x: i32| (30..=40).contains(&x);
    let in_40_50 = |x: i32| (40..=50).contains(&x);
    (in_30_40(a) && in_30_40(b)) || (in_40_50(a) && in_40_50(b))
}

// fn in_30_50(a: i32, b: i32) -> bool {
//     (30 <= a && 40 >= a && 30 <= b && 40 >= b)
//         || (40 <= a && 50 >= a && 40 <= b && 50 >= b)
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_in_30_50() {
        assert_eq!(in_30_50(30, 31), true);
        assert_eq!(in_30_50(30, 41), false);
        assert_eq!(in_30_50(40, 50), true);
    }
}
