// https://codingbat.com/prob/p191363
pub fn make_chocolate(small: u32, big: u32, goal: u32) -> i32 {
    let used_big = if goal / 5 >= big { big } else { goal / 5 };
    let required_small = goal - used_big * 5;

    if required_small <= small {
        required_small as i32
    } else {
        -1i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_make_chocolate() {
        assert_eq!(make_chocolate(4, 1, 9), 4);
        assert_eq!(make_chocolate(4, 1, 10), -1);
        assert_eq!(make_chocolate(4, 1, 7), 2);
    }
}
