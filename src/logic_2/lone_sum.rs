// https://codingbat.com/prob/p148972
pub fn lone_sum(a: i32, b: i32, c: i32) -> i32 {
    let mut sum = 0;

    if a != b && a != c {
        sum += a;
    }

    if b != a && b != c {
        sum += b;
    }

    if c != a && c != b {
        sum += c;
    }

    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lone_sum() {
        assert_eq!(lone_sum(1, 2, 3), 6);
        assert_eq!(lone_sum(3, 2, 3), 2);
        assert_eq!(lone_sum(3, 3, 3), 0);
    }
}
