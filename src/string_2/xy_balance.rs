// https://codingbat.com/prob/p134250
pub fn xy_balance(s: &str) -> bool {
    let x = s.rfind('x');
    let y = s.rfind('y');

    match (x, y) {
        (Some(x_idx), Some(y_idx)) => y_idx > x_idx,
        (Some(_), None) => false,
        (None, Some(_)) => true,
        (None, None) => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_xy_balance() {
        assert_eq!(xy_balance("aaxbby"), true);
        assert_eq!(xy_balance("aaxbb"), false);
        assert_eq!(xy_balance("yaaxbb"), false);
    }
}
