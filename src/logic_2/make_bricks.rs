// https://codingbat.com/prob/p183562
pub fn make_bricks(small: usize, big: usize, goal: usize) -> bool {
    let used_big = if (goal / 5) >= big { big } else { goal / 5 };

    used_big * 5 + small >= goal
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_make_bricks() {
        assert_eq!(make_bricks(3, 1, 8), true);
        assert_eq!(make_bricks(3, 1, 9), false);
        assert_eq!(make_bricks(3, 2, 10), true);
    }
}
