// https://codingbat.com/prob/p107330
pub fn bunny_ears_2(n: u32) -> u32 {
    if n == 0 {
        0
    } else if n % 2 == 0 {
        3 + bunny_ears_2(n - 1)
    } else {
        2 + bunny_ears_2(n - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bunny_ears_2() {
        assert_eq!(bunny_ears_2(0), 0);
        assert_eq!(bunny_ears_2(1), 2);
        assert_eq!(bunny_ears_2(2), 5);
        assert_eq!(bunny_ears_2(3), 7);
        assert_eq!(bunny_ears_2(4), 10);
        assert_eq!(bunny_ears_2(5), 12);
    }
}
