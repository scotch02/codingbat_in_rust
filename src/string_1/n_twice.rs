// https://codingbat.com/prob/p174148
pub fn n_twice(s: &str, n: usize) -> String {
    let mut chars = s.chars();
    let last_n = (&mut chars).rev().take(n).collect::<Vec<char>>();
    let mut result = chars.take(n).collect::<String>();
    result.extend(last_n.into_iter().rev());
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_n_twice() {
        assert_eq!(n_twice("Hello", 2), "Helo");
        assert_eq!(n_twice("Chocolate", 3), "Choate");
        assert_eq!(n_twice("Chocolate", 1), "Ce");
    }
}
