// https://codingbat.com/prob/p140449
pub fn parrot_trouble(talking: bool, hour: i32) -> bool {
    talking && !(7..=20).contains(&hour)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parrot_trouble() {
        assert_eq!(parrot_trouble(true, 6), true);
        assert_eq!(parrot_trouble(true, 7), false);
        assert_eq!(parrot_trouble(false, 6), false);
    }
}
