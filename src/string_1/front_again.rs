// https://codingbat.com/prob/p196652
pub fn front_again(s: &str) -> bool {
    let mut chars = s.chars();

    let first = chars.next();
    let second = chars.next();

    let last = chars.next_back();
    let second_to_last = chars.next_back();

    match (first, second, second_to_last, last) {
        (None, None, None, None) => true,    // or false if required
        (Some(_), None, None, None) => true, // or false if required
        (Some(_), Some(_), None, None) => true,
        (Some(f), Some(s), None, Some(l)) => f == s && s == l,
        (Some(f), Some(s), Some(sl), Some(l)) => f == sl && s == l,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_front_again() {
        assert_eq!(front_again("edited"), true);
        assert_eq!(front_again("edit"), false);
        assert_eq!(front_again("ed"), true);
        assert_eq!(front_again("ede"), false);
        assert_eq!(front_again("eee"), true);
    }
}
