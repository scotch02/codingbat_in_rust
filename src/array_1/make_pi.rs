// https://codingbat.com/prob/p167011
pub fn make_pi() -> [i32; 3] {
    [3, 1, 4]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_make_pi() {
        assert_eq!(make_pi(), [3, 1, 4]);
    }
}
