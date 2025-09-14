// https://codingbat.com/prob/p183592
pub fn front22(s: &str) -> String {
    let p: String = s.chars().take(2).collect();
    format!("{}{}{}", p, s, p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_front22() {
        assert_eq!(front22("kitten"), "kikittenki");
        assert_eq!(front22("Ha"), "HaHaHa");
        assert_eq!(front22("abc"), "ababcab");
    }
}
