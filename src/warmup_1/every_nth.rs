// https://codingbat.com/prob/p196441
pub fn every_nth(s: &str, i: usize) -> String {
    let mut result = String::new();
    for ch in s.chars().step_by(i) {
        result.push(ch)
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_every_nth() {
        assert_eq!(every_nth("Miracle", 2), "Mrce");
        assert_eq!(every_nth("abcdefg", 2), "aceg");
        assert_eq!(every_nth("abcdefg", 3), "adg");
    }
}
