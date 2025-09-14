// https://codingbat.com/prob/p177528
pub fn more_y(strings: &[&str]) -> Vec<String> {
    strings.iter().map(|x| format!("y{}y", x)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_more_y() {
        assert_eq!(more_y(&["a", "b", "c"]), vec!["yay", "yby", "ycy"]);
        assert_eq!(more_y(&["hello", "there"]), vec!["yhelloy", "ytherey"]);
        assert_eq!(more_y(&["yay"]), vec!["yyayy"]);
    }
}
