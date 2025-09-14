// https://codingbat.com/prob/p138990
pub fn close_far(a: i32, b: i32, c: i32) -> bool {
    let ab_distance = (a - b).abs();
    let ac_distance = (a - c).abs();
    let bc_distance = (b - c).abs();

    bc_distance >= 2
        && ((ab_distance <= 1 && ac_distance >= 2) || (ac_distance <= 1 && ab_distance >= 2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_close_far() {
        assert_eq!(close_far(1, 2, 10), true);
        assert_eq!(close_far(1, 2, 3), false);
        assert_eq!(close_far(4, 1, 3), true);
    }
}
