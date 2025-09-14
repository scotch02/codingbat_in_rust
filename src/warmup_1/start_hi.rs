// https://codingbat.com/prob/p191022
pub fn start_hi(s: &str) -> bool {
    s.starts_with("hi")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_start_hi() {
        assert_eq!(start_hi(""), false);
        assert_eq!(start_hi("hi there"), true);
        assert_eq!(start_hi("hi"), true);
        assert_eq!(start_hi("hello hi"), false);
        assert_eq!(start_hi("hi👋k👋i👋t👋t👋e👋"), true);
    }
}
