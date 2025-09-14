// https://codingbat.com/prob/p161056
pub fn make_abba(a: &str, b: &str) -> String {
    format!("{a}{b}{b}{a}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_make_abba() {
        assert_eq!(make_abba("Hi", "Bye"), "HiByeByeHi");
        assert_eq!(make_abba("Yo", "Alice"), "YoAliceAliceYo");
        assert_eq!(make_abba("What", "Up"), "WhatUpUpWhat");
    }
}
