// https://codingbat.com/prob/p181646
pub fn monkey_trouble(a_smile: bool, b_smile: bool) -> bool {
    // (a_smile && b_smile) || (!a_smile && !b_smile)
    a_smile == b_smile
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_monkey_trouble() {
        assert_eq!(monkey_trouble(true, true), true);
        assert_eq!(monkey_trouble(false, false), true);
        assert_eq!(monkey_trouble(true, false), false);
    }
}
