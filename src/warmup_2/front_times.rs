// https://codingbat.com/prob/p101475
pub fn front_times(s: &str, n: usize) -> String {
    s.chars().take(3).collect::<String>().repeat(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_front_times() {
        assert_eq!(front_times("Chocolate", 2), "ChoCho");
        assert_eq!(front_times("Chocolate", 3), "ChoChoCho");
        assert_eq!(front_times("Abc", 3), "AbcAbcAbc");
    }
}
